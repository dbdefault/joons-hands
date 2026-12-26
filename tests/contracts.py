"""Exercise the Hands CLI and MCP contract without launching a real tool."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXE = "joons-hands.exe" if os.name == "nt" else "joons-hands"
BIN = Path(os.getenv("HANDS_TEST_BINARY", ROOT / "target" / "release" / EXE)).resolve()
SAVING = {"screen.flameshot", "screen.sharex", "screen.shot_scraper",
          "screen.grim", "screen.maim", "screen.scrot", "screen.playwright"}


def rpc(proc, method, params, ident=None):
    msg = dict(jsonrpc="2.0", method=method, params=params)
    if ident is not None:
        msg["id"] = ident
    print(json.dumps(msg), file=proc.stdin, flush=True)
    if ident is not None:
        while line := proc.stdout.readline():
            response = json.loads(line)
            if response.get("id") == ident:
                return response
        raise RuntimeError(f"Unexpected EOF for {method}")


def test_server():
    meta = json.loads((ROOT / "module.json").read_bytes())
    spec = json.loads((ROOT / "hands.contract.json").read_bytes())
    declared = {t["id"]: t for t in meta["tools"]}
    expected = {t["tool"]: t for t in spec["contracts"]}
    cli = json.loads(subprocess.check_output([BIN, "list"]))
    listed = {t["tool"]: t for t in cli["tools"]}
    assert len(listed) == len(expected) == len(declared) == 23
    with tempfile.TemporaryDirectory() as tmp:
        # Confine all checks to a probe server and isolated Python stubs.
        env = dict(os.environ, JOONS_CONTRACT_PROBE="1", PATH=tmp)
        for key in list(env):
            if key.startswith("JOONS_HANDS_") and key.endswith("_CMD"):
                del env[key]
        env["JOONS_HANDS_ASIDE_CMD"] = sys.executable
        env["JOONS_HANDS_PLAYWRIGHT_SHOT_CMD"] = ""
        env["JOONS_HANDS_PLAYWRIGHT_CMD"] = sys.executable
        with subprocess.Popen([BIN, "serve"], env=env, cwd=tmp, text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
            rpc(proc, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "fixture", "version": "1"}}, 1)
            rpc(proc, "notifications/initialized", {})
            tools = rpc(proc, "tools/list", {}, 2)["result"]["tools"]
            assert len(tools) == len(listed)
            assert {t["name"] for t in tools} == listed.keys() == expected.keys() == declared.keys()
            for tool in tools:
                name = tool["name"]
                read = tool["annotations"]["readOnlyHint"]
                assert read == listed[name]["read_only"]
                assert read != bool(declared[name].get("metadata_only"))
                assert read != bool(expected[name].get("metadata_only"))
                assert listed[name]["default_command"] == listed[name]["command"]
                if not read:
                    assert tool["inputSchema"] == expected[name]["schema"] == declared[name]["input_schema"]
                if name in SAVING:
                    assert not read, name
                    result = rpc(proc, "tools/call", {"name": name, "arguments": {}}, 3)
                    assert result["error"]["code"] == -32602
                    assert "APPROVAL_REQUIRED" in result["error"]["message"]
            for args in ({"args": ["repl", 1]}, {"args": "repl"}, {"args": None},
                         {"confirm": 1}, {"arg": ["typo"]}):
                result = rpc(proc, "tools/call", {"name": "browser.aside",
                             "arguments": {"confirm": True, **args}}, 4)
                assert result["error"]["code"] == -32602, result
            # Stand in for the upstream program with this Python interpreter.
            for name, code in (("browser.aside", 0), ("browser.aside", 2),
                               ("screen.playwright", 0)):
                fixture = f"import sys; print('fixture'); sys.exit({code})"
                result = rpc(proc, "tools/call", {"name": name, "arguments": {
                    "confirm": True, "args": ["-I", "-c", fixture]}}, 5)["result"]
                data = result["structuredContent"]
                assert bool(result.get("isError")) == bool(code)
                assert data["exit_code"] == code and not data["truncated"]
                assert data["stdout"].strip() == "fixture"
                if code:
                    assert data["ok"] is False and data["status"] == "failed"
                    assert data["error_code"] == "EXIT_NONZERO"
            proc.stdin.close()
            assert proc.wait(timeout=10) == 0
        assert not list(Path(tmp).iterdir())
    print(f"Hands: 23 CLI/MCP contracts, {len(SAVING)} approval gates, 5 invalid inputs, 3 process fixtures")


if __name__ == "__main__":
    test_server()
