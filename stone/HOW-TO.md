# How to

**Change the UI.** Work in this folder. Add a few words to the top of `stone/NOTES.md`. Commit and
push to `main`. GitHub builds it, tests it and keeps a test copy at the foot of the run's page
(Actions > Test copy). Players get nothing yet.

**Try it on your own PC first.** `powershell -ExecutionPolicy Bypass -File stone\build.ps1`,
then double-click `stone\Try it.bat`. Nothing goes to GitHub.

**Send it to players.** Actions > Publish > Run workflow. It builds and tests once more. If all of
it passes, players get it the next time they start the launcher.

**When the official client updates.** You get an issue on GitHub. It has a test copy, or it says
what broke. If the copy is good, Publish with "Include the official update" ticked. If you do
nothing, players stay as they are.

**Take a bad version back.** Releases > the bad one > Delete, and mark the one before as latest.
Launchers go back to it at their next start.
