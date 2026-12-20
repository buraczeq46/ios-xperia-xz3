# Port task status (2026-12-20)

The task asks for research, plan and start, plus tracker setup, one debug CLI,
and language/crate rules. This file records what is actually done, so nothing
is claimed past what exists.

## Done (in the repo, pushed)

- Base forked: funnysky943/ios-akatsuki -> buraczeq46/ios-xperia-xz3
  (ios-sweet, SDM845). Pushed to GitHub.
- Tracker: buraczeq46/ios-xperia-xz3 added for device xperia-xz3 (claim
  approved as owner), lineage recorded (fork-of the akatsuki port; uses
  UniXNU/AdrenoMetal and steelbrain/metal2vulkan for the GPU path).
- References gathered in the scratch dir: ref-pixel3-ios, ref-dipper-xnu,
  ref-AdrenoMetal, ref-metal2vulkan; REFS.md lists all repos with branches
  and purpose.
- Debug material from iOSPlus10 fetched under xnu/patches/debug (bootlog,
  panic-usb, USB-network docs) and scripts/debug/usblog.sh.
- Display constants for the XZ3 (1440x2880) in shim/console.h.
- tools/akatsuki-debug: one Rust CLI wrapping op10tool (USB bootlog, ctl)
  and oneios-tool (adb log, image, phone). It needs Rust 1.95+ to build.
- Tracker skill installed at .claude/skills/iosonand-tracker/SKILL.md;
  .gitignore has .env, cli.mjs, TRACKER_QUEUE.md.

## Blocked or not done

- Not built: this machine has no Rust toolchain, no aarch64 cross gcc, no
  mkbootimg/fastboot, no adb, and the phone is not attached. No image was
  built and nothing was booted, so no status was changed to works.
- Tracker status writes for xperia-xz3 need a device claim approved by an
  admin (claim 140 is pending). Repo/lineage writes work because the repo is
  owned.
- The XZ3 DTS (FB address, touch, clocks) still has to be taken from the
  phone's live FDT or the vendor dtb, which needs the device.
- Kernel and GPU work is continuing from the akatsuki patches already in
  xnu/patches (0215-0231); the next step there is the GPU path, see PLAN.md.
