# 03 — Open Questions

When a question is answered, the answer is recorded as a decision in `02-decisions.md` and the
question is removed from this list. Decisions marked **Proposed** in the decision log are also open
to the owner's review; they are not repeated here.

## Distribution
- **Q1. Code signing: which route, and when?** The first releases ship unsigned (spec 16 §6).
  - **macOS:** the Apple Developer Program ($99 a year) gives a Developer ID certificate and
    notarization, which removes Gatekeeper's warning for binaries downloaded through a browser.
    Installs through Homebrew, `curl`, or the install script are not affected.
  - **Windows:** options include the SignPath Foundation (free for open-source projects, needs an
    existing public release), Azure Trusted Signing, or a commercial certificate. Unsigned console
    programs started from a terminal rarely trigger SmartScreen; installs through winget and Scoop
    avoid most warnings.
- **Q2. Homebrew: our own tap only, or also homebrew-core?** Homebrew-core requires a project to be
  reasonably well known first. Plan: start with the tap `richarddlarson/homebrew-tap` (R-012) and
  submit to homebrew-core once tmdu qualifies.
- **Q3. A Windows MSI installer?** The plan is a zip, `install.ps1`, winget, and Scoop. An MSI
  (built with WiX) helps managed corporate deployment but adds a build tool and upkeep. Add only if
  users ask.

## Features
- **Q4. Should tmdu ever delete files?** WinDirStat can delete or move items to the trash. tmdu 1.x is
  strictly read-only (D-010). A later version could offer "move to trash" with confirmation (R-016),
  but it changes the tool's safety promise. The owner decides.
- **Q5. A configuration file?** For example to set a default style or color depth. 1.0 has none
  (D-010); environment variables or a small TOML file could come later if people ask.
