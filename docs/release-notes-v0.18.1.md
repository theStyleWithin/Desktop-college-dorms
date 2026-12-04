## v0.18.1: A fix for the model list 🔧

A small fix release on top of v0.18.0 (the Transform Update, which is still where all the new things are described).

### 🔧 Fixed
- **The list of models in Settings was unreadable.** Each row was squeezed to a fixed height, so the text of one model ran over the next, and you couldn't tell which Download button went with which model. This happened on the phone and on the desktop; the long notes added to the community models in v0.18.0 made it much worse. Each model now has its own clear row, with its notes wrapping beside the Download button. The list of models you already have installed is fixed the same way.

### 🏗️ Behind the scenes
- The automated builds now allow the end-to-end tests 50 minutes instead of 30. They had grown past 30 and the v0.18.0 release only went out after a second try.

### ⚠️ A warning about what is and isn't tested
The developer tests this app on **Linux (the AppImage)** and on **Android**. **These are built by the project's automated builds but the developer does not test them:**
- the **Windows** installer and the portable `.exe`,
- the **Flatpak and AUR packages**, which nobody has built yet (they come as a hand-off bundle with every release).

If something doesn't work for you on one of these, that is probably a real problem nobody has seen yet. Please say so on the project's issues page.
