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
          "screen.grim", "screen.maim", "screen.scrot", "screen.playwright",
          "screen.xcap"}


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
    assert len(listed) == 23
    assert len(expected) == len(declared) == 24
    assert set(listed) | {"hands.programs"} == set(expected) == set(declared)
    with tempfile.TemporaryDirectory() as tmp:
        # Confine all checks to a probe server and isolated Python stubs.
        env = dict(os.environ, JOONS_CONTRACT_PROBE="1", PATH=tmp)
        for key in list(env):
            if key.startswith("JOONS_HANDS_") and key.endswith("_CMD"):
                del env[key]
        env["JOONS_HANDS_ASIDE_CMD"] = sys.executable
        env["JOONS_HANDS_PLAYWRIGHT_SHOT_CMD"] = ""
        env["JOONS_HANDS_PLAYWRIGHT_CMD"] = sys.executable
        env["JOONS_HANDS_GRIM_CMD"] = sys.executable
        env["JOONS_HANDS_NEXUS_CMD"] = sys.executable
        with subprocess.Popen([BIN, "serve"], env=env, cwd=tmp, text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
            rpc(proc, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "fixture", "version": "1"}}, 1)
            rpc(proc, "notifications/initialized", {})
            tools = rpc(proc, "tools/list", {}, 2)["result"]["tools"]
            assert len(tools) == len(listed) + 1
            assert {t["name"] for t in tools} == expected.keys() == declared.keys()
            for tool in tools:
                name = tool["name"]
                read = tool["annotations"]["readOnlyHint"]
                if name == "hands.programs":
                    assert read and not tool["annotations"]["destructiveHint"]
                    assert not tool["annotations"]["openWorldHint"]
                    assert not declared[name].get("metadata_only")
                    assert not expected[name].get("metadata_only")
                    assert set(tool["inputSchema"]["properties"]) == {"confirm"}
                    assert tool["inputSchema"]["additionalProperties"] is False
                    assert "args" not in tool["inputSchema"]["properties"]
                    report = rpc(proc, "tools/call", {"name": name, "arguments": {}}, 25)
                    probe = report["result"]["structuredContent"]
                    assert probe["probe"] and probe["tool"] == name and "tools" not in probe
                    continue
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
                               ("screen.playwright", 0), ("screen.playwright", 1),
                               ("screen.grim", 1), ("hands.nexus", 1)):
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
                else:
                    assert data["ok"] is True
            missing = rpc(proc, "tools/call", {"name": "browser.steel",
                          "arguments": {"confirm": True, "args": ["--help"]}}, 6)
            assert "error" not in missing, missing
            failed = missing["result"]
            assert failed.get("isError") is True
            body = failed["structuredContent"]
            assert body["ok"] is False and body["error_code"] == "NOT_CONFIGURED"
            assert body["reason_code"] == "EXECUTABLE_NOT_FOUND"
            assert "Steel Browser" in body["message"]
            assert "hands.programs" in body["message"]
            proc.stdin.close()
            assert proc.wait(timeout=10) == 0
        assert not list(Path(tmp).iterdir())
    print(f"Hands: 23 wrapper contracts and a read-only program lookup, {len(SAVING)} approval gates, 5 invalid inputs, 6 process fixtures, 1 missing-program fixture")


def test_lookup():
    def start(proc):
        rpc(proc, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "fixture", "version": "1"}}, 1)
        rpc(proc, "notifications/initialized", {})

    def lookup(proc, body):
        return rpc(proc, "tools/call", {"name": "hands.programs", "arguments": body}, 3)

    with tempfile.TemporaryDirectory(prefix="private-hands-root-") as tmp:
        root = Path(tmp)
        # The CLI and server receive a minimal search path. Nothing here may run.
        env = {k: v for k, v in os.environ.items()
               if not k.startswith("JOONS_HANDS_") and k != "JOONS_CONTRACT_PROBE"}
        env.update(PATH=tmp, JOONS_HANDS_CUA_CMD=str(root / "private-cua"),
                   JOONS_HANDS_PLAYWRIGHT_CMD=sys.executable, JOONS_HANDS_PLAYWRIGHT_SHOT_CMD="")
        ext = ".exe" if os.name == "nt" else ""
        marker = root / "would-have-run"
        target = root / ("windows-mcp" + ext)
        if os.name == "nt":
            # Use a harmless file, not a usable controller.
            target.write_bytes(b"test")
        else:
            target.write_text("#!/bin/sh\n: > would-have-run\n")
            target.chmod(0o700)
        (root / ("nexus-windows" + ext)).mkdir()
        (root / ("cua" + ext)).touch(mode=0o700)
        with subprocess.Popen([BIN, "serve"], env=env, cwd=tmp, text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE) as proc:
            start(proc)
            result = lookup(proc, {})
            assert "result" in result, "hands.programs is missing from the running server"
            data = result["result"]["structuredContent"]
            assert data["lookup_only"] and data["platform"] == ("windows" if os.name == "nt" else "linux")
            assert "private-" not in json.dumps(result) and sys.executable not in str(result)
            checks = data["tools"]
            assert len(checks) == 23
            assert checks["hands.windows_mcp"]["status"] == "found"
            assert checks["hands.nexus"]["status"] == "unusable"
            assert checks["hands.cua"]["status"] == "missing"
            assert checks["hands.cua"]["configured_by"] == "JOONS_HANDS_CUA_CMD"
            assert checks["hands.cua"]["reason_code"] == "EXECUTABLE_NOT_FOUND"
            assert checks["screen.playwright"]["status"] == "found"
            assert checks["screen.playwright"]["configured_by"] == "JOONS_HANDS_PLAYWRIGHT_CMD"
            assert checks["browser.playwright_headless"]["status"] == "found"
            assert not marker.exists()
            assert json.loads(subprocess.check_output([BIN, "programs"], cwd=tmp, env=env)) == data
            for body in ({"args": []}, {"path": "no"}, {"confirm": "true"}, {"confirm": None}):
                assert lookup(proc, body)["error"]["code"] == -32602
            for body in ({"confirm": True}, {"confirm": False}):
                assert lookup(proc, body)["result"]["structuredContent"] == data
            target.unlink()
            assert lookup(proc, {})["result"]["structuredContent"]["tools"]["hands.windows_mcp"]["status"] == "missing"
            # Missing tools must still require approval before an attempted launch.
            denied = rpc(proc, "tools/call", {"name": "hands.cua", "arguments": {"confirm": False}}, 5)
            assert "APPROVAL_REQUIRED" in denied["error"]["message"]
            missing = rpc(proc, "tools/call", {"name": "hands.cua", "arguments": {"confirm": True}}, 5)
            assert "error" not in missing, missing
            failed = missing["result"]
            assert failed.get("isError") is True
            body = failed["structuredContent"]
            assert body["error_code"] == "NOT_CONFIGURED"
            assert body["reason_code"] == "EXECUTABLE_NOT_FOUND"
            assert "hands.programs" in body["message"]
            assert not marker.exists()
            proc.stdin.close()
            assert proc.wait(timeout=10) == 0
            assert "private-" not in proc.stderr.read()
    print("Hands lookup passed for 23 wrappers, including overrides and missing programs")


if __name__ == "__main__":
    test_lookup()
    test_server()
