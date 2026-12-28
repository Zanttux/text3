### Internal
- Microsoft Store upload: a refused submission says why in the log, and a new
  manual workflow finishes the draft that a failed upload left behind (#1053).

## Status
- Microsoft Store: the first live API upload (v0.2.7) was refused with HTTP
  400 and left a draft. The script now logs the API's reason, and the manual
  workflow "Store submission (retry)" finishes that draft from main (#1053).
