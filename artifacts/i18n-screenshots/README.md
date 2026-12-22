# Android i18n visual audit (partial)

These 29 unmodified PNGs document the independent audit of source commit `051f99bc1ebb9b1cc1ab6f7227ecf49c171ffeea`, not a completed acceptance test. Each locale directory contains `robolectric/` source-rendered images; `en/emulator/` contains the one valid Android emulator screenshot. All images are 720 × 1280 pixels (360 × 640 dp). The two capture methods are deliberately kept separate. No fabricated screenshots are included.

The following is the original audit record, recorded before this artifact-only commit.

```text
Sudoku-Research Android i18n independent audit
Branch: Codex/Collaborator-Android-i18n
Commit: 051f99bc1ebb9b1cc1ab6f7227ecf49c171ffeea
APK: Debug 4.0.0-dev (dual ABI, ARM64 and x86_64)
APK SHA256: 028e1e5c6c20067d6d780806ca32acc4e1f3c46c7f73b6873f1cba9ecd4855f0

Android-emulator (1 PNG):
Android 14 API 34 x86_64, official Android emulator, 720x1280 px, density 320
(360 x 640 dp), software CPU/GPU emulation, no KVM. Installed actual built APK
and launched MainActivity with the OS app locale set to en. Captured through
adb exec-out screencap -p; inspected the returned PNG. Further navigation
was blocked by recurrent Android System UI/system process ANR dialogs and
black screens. These environmental errors must not be attributed to the
Sudoku app alone. This is NOT a complete emulator or performance validation.

Robolectric-native (28 PNGs; supplemental):
API 34, Native graphics, 360 x 640 dp. The original app MainActivity,
Compose UI and native host engine were executed in a local test environment.
A temporary test drove real Compose actions and drew Activity decorView to
a bitmap on the UI thread. This is real source-based UI rendering, NOT an
AI-generated mockup, but NOT an emulator/device screenshot. The four locales
(zh-CN, en, ja, fr) each have seven renders:
play, create, settings, language, solver, tdoku top, tdoku scrolled bottom.
Order-dialog capture was not completed; proof details and difficulty report
were not visually captured. The original language-navigation and resource
tests passed; the supplementary custom test reached the seven captures in
all four locales but its additional order-dialog step timed out. No changes
to the remote branch or its application code were made.

Build: :app:assembleDebug passed (39 tasks executed).
Original test suite: :app:testDebugUnitTest: 22/23 passed; all six new
internationalization tests passed. The single failure was
GameScreenTest.landscapeHasGridAndControls (waiting for hardcoded Chinese
"做题"). Method-level qualifier lacked zh-rCN. A local one-line experiment
adding zh-rCN to that qualifier made the isolated test pass. Reverted local
change. No remote modification or merge.

Visual findings:
- All four locales render the six core pages with functioning localized
  text and no obvious overlaps in the captured viewport.
- English Generate puzzle and Japanese/French longer generation labels
  have too little left/right padding; French and Japanese wrap the entire
  generation button onto the next row. Consider proper button content
  padding and width rather than reducing font size.
- In French Create, closing guillemet + period are stranded on a separate
  line. Use a French non-breaking space before closing guillemets.
- French solver title and Backtracking label wrap to two lines, but do not
  overlap the back button, radio or help icons in this configuration.
- Tdoku paragraphs and links wrap and the bottom can be reached by scroll.
- Below-viewport content is not evidence of clipping if scroll is available.
- More real device checks are required for all languages, especially
  dynamic proof details, rating reports, runtime language switching/state,
  larger font scale, dark theme and landscape. Do not treat this bundle
  as satisfying the original all-languages real-device screenshot gate.
```
