# Working on ios-sweet

- Read `NOTES.md` before starting; it contains the project goal, hardware facts,
  current blocker, local artifact locations and the next concrete action.
- The user switches agents frequently. Update the active handoff in `NOTES.md`
  after each milestone and before stopping. Record commits, CI run IDs, exact
  build/boot results and unfinished work. Distinguish observations from guesses.
- Commit completed changes. Use `gh` for GitHub Actions kernel builds and logs.
  Local single-file cross-compiles are useful before spending a CI run.
- Device bring-up uses temporary `fastboot boot` images. Preserve the Android
  installation and partition backups. The user approved (2026-12-20) using
  internal UFS for iOS and said Android may be deleted: the iOS root goes
  into the existing `userdata` partition (no GPT changes). Keep bootloaders,
  recovery, modem, persist and the backups intact, and confirm each
  destructive step with the user before running it.
- Keep device dumps, serial numbers and downloaded Apple artifacts out of git.

## iOSOnAnd tracker

This port is at https://hackios.appaiproxy.com/device/xperia-xz3; follow the
iosonand-tracker skill (.claude/skills/iosonand-tracker/SKILL.md; latest at
https://hackios.appaiproxy.com/SKILL.md) — ask once how tracker updates and
release posts should go (auto, ask, off in ~/.config/iosonand/agent-prefs.json),
update after a phone boot or release as chosen, always ask and show the file and
caption before uploading any image or video, and only claim what a log, capture
or pushed doc shows.

Also write the language and crate-import rule from step 7 there.

Keep the tracker updated from your repo (https://hackios.appaiproxy.com/docs/maintain-a-repo).
