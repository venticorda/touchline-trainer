# Touchline Trainer — first safety patch (development)

Based on FM27 Trainer 0.2.8 by Sem Hiel (MIT); original licence and credits are retained.

- Separate configuration and effectiveness data from the original application.
- Automatic training starts disabled on a fresh install.
- Reject incomplete or malformed calendar data before applying a plan.
- Do not overwrite days containing unrecognised session codes, match days, travel days, today or past days.
- Estimate future tactical progress from the merged calendar rather than the unconstrained weekly proposal. This is still a heuristic, not verified in-game progress.
- Add unit tests for calendar decoding and protected days.

This is a development branch, not an in-game-tested release. Run both app and agent tests on Windows before use. Back up the FM save and close the original trainer before testing any automatic calendar changes.
