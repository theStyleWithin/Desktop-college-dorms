## v0.18.0: The Transform Update 🦋

Emoji and stickers get a proper library, you can browse emoji.gg from inside the app, and any character can **Transform** into someone else for a while, without making a new character.

### 🦋 Transform
A **Transform** is a name, an optional picture and a description of who someone turns into. It changes a character **in one chat only**: the saved character is never touched, so one character can be a pirate captain in one chat and a tiny dragon in another, and you don't need a new character (or the storage and context a new character takes) for each.
- **A new Transform page**, right under Tokenator in the side bar. Make, edit, delete and pick a picture for your Transforms (or start from an example), and choose how each one works: **stay themselves, with this added on top** (they keep their nature and memories), or **become someone completely different** (their own description and personality are set aside, which also uses less of the prompt).
- **Try it on Tokenator first.** Tokenator is the test subject: it plays the Transform in a small chat, using what is in the editor right now (you don't have to save first), so you can see how your model reads it before using it on a real character. Write (OOC) to talk to Tokenator itself.
- **Put one on in a chat** with the **🦋 button** beside the message box (pick who, in a group, then a saved Transform, or describe something new, or change them back), or by typing **`/transform <character> <a saved Transform's name, or a description>`**. `/transform <character> off` changes them back, and `/transform` on its own says who is transformed. In a one-to-one chat you can leave the character out. A chip under the chat's title shows who is transformed, with a **change back** button.
- A chat keeps its own copy of what a character is wearing, so editing or deleting the saved Transform later does not change a chat already using it. The other characters in the chat are told too, so they react to it.
- Transforms (and their pictures) are included in profile backups. What each chat's characters are currently wearing is **not** included in a backup.

### 😀 A better emoji and sticker library
Settings → Customization → Emoji & stickers is now a library rather than a list.
- **A grid you can drag** to put your emoji and stickers in the order you like.
- **Folders and sub-folders.** Drag emoji and stickers into folders (and folders into folders); deleting a folder moves what was inside it up a level instead of deleting it.
- **Tags** on every picture, and a search across names, meanings and tags. The emoji picker in a chat can search and filter by folder too.
- **Hide from the characters.** Pictures can be marked 🙈 so characters are not told about them. Characters are told about up to 60 emoji and 24 stickers, so a big library doesn't fill the prompt. The library holds up to 500 emoji and 300 stickers.
- Folders made this way are included in profile backups.

### 🌐 Browse emoji.gg
**Browse emoji.gg** (in the emoji library) opens a window with the pictures from [emoji.gg](https://emoji.gg/): search, categories, animated only, sort, and pages. Choose one and **save it as an emoji or a sticker**, straight into a folder of your choice. Each picture keeps who made it, shown as a credit, and the window says that the pictures belong to their creators.
- The list is fetched when you open the window and kept on your device for a day; it is never built into the app. Adult-category pictures are hidden unless you switch them on.
- Needs an internet connection. emoji.gg is a separate site run by other people.

### 🤖 Community models in the model list
Four more models from a community collection on archive.org join the list, in order from light to heavy, each marked as a community model: **RoleplayLake 7B**, **Lelantos Noro Lamia Maid 7B**, **The Omega Directive 12B** and **Solar Uncensored Luna 10.7B** (about 6 to 9 GB each).
- They are never the app's own recommendation for your computer.
- Their replies are **not filtered**, they are not made by this app, and you should check each model's own license before sharing anything made with it.
- After a download the app checks the file's size and fingerprint (SHA-1) against what it expects, and refuses a file that does not match.

### 🔧 Smaller fixes
- The emoji.gg previews are now allowed to display in the app window (the cache folder was not on the list of folders the window may read).

### ⚠️ A warning about what is and isn't tested
The developer tests this app on **Linux (the AppImage)** and on **Android**. **These are built by the project's automated builds but the developer does not test them:**
- the **Windows** installer and the portable `.exe`,
- the **Flatpak and AUR packages**, which nobody has built yet (they come as a hand-off bundle with every release).

If something doesn't work for you on one of these, that is probably a real problem nobody has seen yet. Please say so on the project's issues page.

### Not yet
- Transform is typed or picked in a chat; there is no place yet to give a Transform its own sample replies, and a Transform on a character is not shown on that character's card.
- stickers.gg (a separate site from emoji.gg) is not part of the browser.
