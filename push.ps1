
Set-Location C:\AI_work\joons3-muse\joons-hands
git init -b main
git config user.name "Muse"
git add -A
git commit -m "JOONS Hands 261218: browser, computer control and screenshot pure program wrappers"
gh repo create dbdefault/joons-hands --public --source . --push
git checkout -b muse/next-261218
git commit --allow-empty -m "chore: muse next branch"
git push -u origin muse/next-261218
gh pr create --base main --head muse/next-261218 --title "JOONS Hands 261218" --body "Browser, computer control and screenshot module: 23 pure programs as separate tools, approval gate on state-changing tools."
git rev-parse HEAD
git rev-parse HEAD~1
