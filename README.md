# Desktop College Dorms

[![Your app | AlternativeTo](https://alternativeto.net/static/badges/badge-compact-dark.svg)](https://alternativeto.net/software/your-app/about/?utm_source=badge&utm_medium=referral)

An offline-first desktop app (**Desktop College Dorms**) and Android app (**Mobile College Dorms**) for creating AI characters and chatting with them: one-on-one, in group
chats, or in Discord-style channels where the characters talk to each other too.

Everything lives on your device. A local model engine (llama.cpp) is **built in**, so there is nothing else to install.
Cloud APIs are optional and use your own key.

> The "dorm" theme is a skin: dorms are spaces with their own channels, like servers in Discord.

## Screenshots

Rendered from the real app with original demo characters. (Cards, chats and avatars here are made up for the screenshots.)

**New in 0.13**

| | |
|---|---|
| ![Profile decorations](docs/screenshots/desktop-decorations.png)<br>**Profile decorations**: nameplates, wreaths, moving backgrounds and a name tag for you, for your characters (or let the model dress them) and for rooms | ![Playbook panel](docs/screenshots/desktop-playbook-panel.png)<br>**Playbooks**: a story's values and rules. The characters are told the values (trust, mood, hunger...), and rules change them as you talk |
| ![Playbooks](docs/screenshots/desktop-playbooks.png)<br>**Playbooks page**: your playbooks and ready-made starters, with folders to keep them tidy | ![Playbook editor](docs/screenshots/desktop-playbook-editor.png)<br>**Playbook editor**: values, rules (checks, chances, even a question for the model), lorebooks and starting scenarios |
| ![Write a novel](docs/screenshots/desktop-novel.png)<br>**Write a novel**: beside Regenerate and Continue. Pick the plot, tone and length; read at your own pace while it keeps writing, planned to fit a free model's daily limit | ![World overview](docs/screenshots/desktop-world-overview.png)<br>**Worlds**: folders of connected rooms, with background lore to read before you dive in, and lorebooks that apply to every chat there |
| ![Folders](docs/screenshots/desktop-folders.png)<br>**Folders** for lorebooks and playbooks: nest them, drag things in, rename any time | ![Profile menu](docs/screenshots/desktop-profile-menu.png)<br>**Right-click your profile**: quick settings, switch accounts, hide an account (shown again from Settings) |
| ![Quick settings](docs/screenshots/desktop-quick-settings.png)<br>**Quick settings**: theme, text size, animation and who you are playing as | ![Side bar](docs/screenshots/desktop-side-bar.png)<br>**Side bar**: rename Recent, Favorites and Most used, and flip between several picture frames with the arrows |

Also new: **emoji and stickers** (everywhere or per room, and the characters use them), **room galleries**, moving **GIF backdrops** kept light, **Left / Right / Backspace** to go back and forward, and personas are now optional.

**Before that**

| | |
|---|---|
| ![Characters list](docs/screenshots/desktop-channel.png)<br>**Characters list** (here beside a dorm channel, where characters talk to you and to each other): a members-style list on the right with a round avatar, a presence light (green, amber or red from the model behind them) and a status bubble in each character's voice | ![Side bar](docs/screenshots/desktop-side-bar.png)<br>**Your own side bar**: drag items into your order; **Recent chats**, **Favorites** (no limit), **Most used** and a **Picture frame** fill the empty space |
| ![Gallery editor](docs/screenshots/desktop-gallery-editor.png)<br>**Character galleries**: give a character a whole gallery, tag each picture with the moods it fits, and choose fixed, random or match-the-mood | ![Mood picture in chat](docs/screenshots/desktop-gallery-chat.png)<br>**Mood pictures**: a happy reply shows the happy picture, a sad one the sad picture, detected on your device |
| ![Pathways map](docs/screenshots/desktop-pathways-map.png)<br>**Pathways map**: rooms inside rooms, and one-way exits (up to three per room) you draw by dragging from a room's handle onto another | ![Walking between rooms](docs/screenshots/desktop-go-to.png)<br>**Walk the story**: the **Go to…** menu moves the same chat into another room; a line marks the move and the characters know where they are |
| ![Picture frame chooser](docs/screenshots/desktop-picture-frame.png)<br>**Picture frame**: choose who hangs in it and they stay there until you change it | |

**More of the app**

| | |
|---|---|
| ![Home](docs/screenshots/desktop-home.png)<br>**Home**: jump back into chats, your characters at a glance | ![Library](docs/screenshots/desktop-library.png)<br>**Library**: search, tags, favorites, import cards |
| ![Direct chat](docs/screenshots/desktop-chat.png)<br>**Chat**: swipe, regenerate, continue, edit; image, GIF, video or live 3D VRM beside it | ![Editor](docs/screenshots/desktop-editor.png)<br>**Character editor**: Chub-style, with live token counts |
| ![Models](docs/screenshots/desktop-models.png)<br>**Built-in models**: sized to your computer, resumable downloads | ![Other API](docs/screenshots/desktop-other-api.png)<br>**Other API**: plug in any OpenAI- or Anthropic-style service |
| ![Light theme](docs/screenshots/desktop-light-theme.png)<br>**Themes**: dusk, midnight and a light "paper" theme | ![Welcome](docs/screenshots/desktop-welcome.png)<br>**Profiles**: local accounts with an optional passcode, or hop in as a guest |
| ![Profile settings](docs/screenshots/desktop-profile.png)<br>**Profile settings**: passcode, backup, **Eject**, delete | |

**Phone layout** (the Android app uses this same interface; shown here at phone width)

<p>
  <img src="docs/screenshots/mobile-home.png" alt="Home on a phone" width="200">
  <img src="docs/screenshots/mobile-library.png" alt="Library on a phone" width="200">
  <img src="docs/screenshots/mobile-channel.png" alt="A channel on a phone" width="200">
  <img src="docs/screenshots/mobile-settings.png" alt="Settings on a phone" width="200">
  <img src="docs/screenshots/mobile-welcome.png" alt="Profile picker on a phone" width="200">
  <img src="docs/screenshots/mobile-profile.png" alt="Profile settings on a phone" width="200">
</p>

> Regenerate them any time with `tests/e2e/screenshots.py` (see the script's header).

## Features

- **Characters** with JPG / PNG / WebP / GIF / MP4 / WebM avatars and **VRM / VRoid 3D models** (VRM 0.x and 1.0). The avatar can come from a file (**Upload**, or drop one on the picture), from a **picture link** (paste a web address into the box under Upload and press Use link: on a web page, right-click a picture and choose Copy image address), or from a picture you copied from the internet and pasted into the Avatar section. A picture from a link or the clipboard is positioned and saved exactly like an upload
- **Gallery**: a quick look at all the art, for when you aren't chatting. Every character is an art folder holding their profile picture; a character with a gallery of their own has it as a sub folder inside. You can add pictures to a character's own gallery by pasting a picture link (or a copied picture) in the Gallery, or in the Gallery section of the character's editor: the app fetches it, checks that it is a picture, GIF or short video, and adds it like an upload. Click a picture to see it big (arrow keys or the arrow buttons move between the folder's pictures, Escape closes), with **Open character** to jump to its editor. It has a search, an "only characters with a gallery" switch, and follows your character order. **Comments**: every picture in the big viewer has its own comment section, like a forum thread, for your own notes about a picture you like. Write as many comments as you like on a picture, whenever you like, **reply** to any comment (replies to replies are shown indented), **edit** or **delete** your comments (deleting one asks first and takes its replies with it), and a picture with comments shows a 💬 count. They are kept only on this device (nothing is sent anywhere), per profile, and travel with backups and Wi-Fi transfers; a comment can be up to 20,000 characters but a picture has no limit on how many. **Add a folder from my computer** (desktop only) puts any folder of pictures on this computer in the Gallery under **From my computer**, with nothing to do with any character: its subfolders show up as folders inside, and everything opens in the same big viewer. Nothing in it is copied, changed or deleted, and taking a folder off the Gallery (the ✕ on its card) only forgets it. It is only for looking: nothing in it changes anything. Pictures in it show as small copies kept in the app's data folder (so a folder of huge photos or 4K clips never fills the memory), and the big viewer opens the real file. **Add folder** (top right of the Gallery) opens a menu: **Pick from desktop** (desktop only), **Copy from a link…** (the app copies a picture, GIF or short video from a web address into one of your own folders, or a new one) and **New gallery folder…**. A folder you make in the app is kept by the app (🗂️): add pictures to it from links or files, delete single pictures, or delete the whole folder (that asks first and deletes its pictures). These folders live in the app's data folder and are not part of profile backups yet. **Arranging**: drag any folder to put it where you like (or press **↔ Arrange** for arrows on each folder, which also works on a touch screen, or Alt and an arrow key on a focused folder); the order is remembered. **File sizes**: a gallery (a character's own, or a folder you make) takes pictures and GIFs up to 60 MB and videos up to 500 MB, so a long 4K clip fits; a link can fetch up to 150 MB. **Add files to a character's gallery from the Gallery**: open the character's folder and press **＋ Add files…** (the files are copied into their gallery, the same as in the character editor) or **🔗 Link files…** (desktop; remembers where they are); a link box is there too. **Link instead of copy** (desktop): in a character's gallery editor, **Link a file without copying…** (or switch on **Settings → Customization → Gallery files → Link files instead of copying them** so the picture chooser always links; pasted pictures, links and dropped files are still copied) remembers where a big video (or any picture) is on your computer instead of making a copy, so it takes no extra space and has no size limit. The app never changes, moves or deletes that file (removing it from the gallery only forgets it); if you move or delete it yourself, it stops showing. Linked files aren't included in profile backups. **Relocate**: if you move a folder from your computer, press its 📍 on the Gallery's home page (always shown when the folder can't be found) and choose its new place: the Gallery looks there from then on and the comments on its pictures come along. For linked gallery files, a **📍 Relocate…** button on each linked picture in the character's gallery editor points it at its new place (and any other linked file that was in the same old folder and is in the new one is pointed there too, so moving a folder of videos is one choice); a linked file that can't be found says so. Folders kept by the app have nothing to relocate. **Resizable cards**: every folder card on the Gallery's home page has a ⤡ corner (shown when you point at the card, always on a touch screen): drag it to make the card wider (up to the width of the page) and taller, or hold Shift and press the arrow keys on it. A stretched card has a ↺ button, and double-clicking the corner, to go back to the usual size. The sizes are kept for your profile. The switch **All folders in one place** puts character folders and your other folders in one grid, instead of two sections. **Panel beside the picture**: the big viewer's side panel can be flipped **below** the picture (a wider box to type in, remembered) and can switch between **Comments** and **Talk to a character**. Pick any of your characters and chat with them about what you're looking at: they are told what it is, and, for a picture, they can really see it when your model can see pictures (a smaller copy of it goes to the model you already chose, nothing anywhere else; untick **Let them see this picture** to keep it private). For a video they only know its name and how far in you are, never its frames. Those chats are kept on this device only, per picture and character, and don't show up in your normal chats. **Viewer**: scroll or press + / - to zoom a picture, drag to move it, double-click to zoom in and out (0 resets), and choose **Fit**, **1:1**, **Fill** or **Stretch** (remembered). GIFs and videos zoom the same way. Videos also get a player with play, seek, volume, speed, loop, full screen and their size (Space, M, F, Shift+arrows); how well 4K plays depends on your system's video codecs (some use HEVC/AV1). A 3D (VRM) model has no flat picture, so it is marked as a 3D model. It sits right after Characters in the side bar (for people who arranged theirs, it is slotted in after Characters once, and can be dragged anywhere like the rest).
- **A real 3D viewer**: the character stands in a furnished dorm room (night window, rug, bed, desk, string lights) with soft shadows.
  Drag to turn, scroll or pinch to zoom, double-click to reset, and open the **big viewer** for the whole room.
  The big viewer is a real window: drag its title bar to move it, pull any edge or corner to resize it (it remembers its size), or use **theatre mode** (T) or **full screen** (F). Esc steps back one level.
  She breathes, blinks, sways and follows you with her eyes. **Soft-body physics** run from the model's own spring bones
  (hair, skirt, sleeves, ears, chest): Natural / Bouncy / Off, plus a hop button to see them move.
- **She has a life of her own** (no AI needed): when you aren't talking to her she wanders the room, scrolls her phone (and sometimes
  gets annoyed, amused or upset at something she reads), drinks coffee at her desk, sits on the bed and goes to sleep, with the time of
  day nudging what she does. The moment you start typing she stops and pays attention. Turn it off with the 🎭 button.
- **Wardrobe** (👕 button in the 3D viewer): add extra outfits for a 3D character, which are other `.vrm` files of the same character in
  different clothes, and switch between them (rename and remove too). They are saved with the character and travel in backups.
  Accessories switch on and off: **cat, dog, fox, raccoon, bunny and wolf ears and their tails**, plus glasses, hats, hair accessories,
  bags and shoes, each remembered per model. Outfits change by swapping model files; individual garments are not switched off one by one.
- **Pause / Play** (or the Space bar) freezes her in place like a video: pose, walking, breathing, blinking and physics all stop,
  while you can still orbit the camera around her.
- **Talk to her inside the scene**: the big viewer has a see-through message bar along the bottom (type, or tap the mic), and her reply
  appears in a **manga-style speech balloon above her head** as it is written, a page at a time for long replies (click to move on).
- **Voice input**: the 🎤 button in a chat listens, turns your speech into text, and sends it, so the character can hear you and answer.
  It works with any speech-to-text server that offers `/v1/audio/transcriptions`: OpenAI or Groq (cloud), or a **local Whisper server**
  such as whisper.cpp's `whisper-server` for fully offline voice. Nothing is recorded unless you press the mic; the recording goes only to the
  server you choose in Settings → Voice (https required unless it's on your own network). Voice works best with a fast cloud API or a local
  model that fits your hardware. Microphone access depends on the system: the app opts in on Linux, Windows asks you, and Android asks for the permission.
- **Virtual hands** for the 3D viewer, with three gestures (🖐 open, 👆 point, 🤏 pinch; switch with the buttons, **P** and **G**, or your controller):
  - **Pet** (open hands): stroke her head or ears and she leans into your hand, half-closes her eyes and smiles; your controller rumbles gently.
  - **Poke** (pointing finger): click a spot and she reacts to *where* you poked: a giggle for a cheek, a flick of annoyance for the forehead,
    a boop on the nose, a squeal for an ear, a startled look over her shoulder from behind, a playful poke back at her hand. Poke her again and again
    and she gets annoyed. (Only ordinary places react: face, ears, shoulders, arms, hands and back.)
  - **Tickle**: press and hold with the pointing finger and the fingers wiggle. The laugh builds the longer you go (ears, arms, shoulders, back and hands are
    ticklish), and if you catch her in the middle of a big stretch she is caught off guard and bursts out laughing.
  - **Pick up** (pinch): pinch her by the scruff and lift her into the air. She dangles from your fingertips and swings like a pendulum as you move
    your hand, and she either panics (kicking, flailing, yelling) or hangs limp and sulks. Carry her somewhere else in the room (scroll to push her
    in or out), then let go: she drops, squashes on the floor, sees stars, and carries on from wherever you put her. Silly on purpose.
  - **Controllers**: Xbox, PlayStation (DualShock 4, DualSense), Nintendo (Switch Pro, Joy-Con), Steam Controller and Steam Deck (through Steam Input)
    and most other pads work. Sticks move the hands, triggers reach in, bumpers pull back; D-pad left / up / right pick open hands / point / pinch,
    the top button cycles, the bottom button (A, Cross, B) and left button act with the right and left hand (tap to poke, hold to tickle or pinch). Hints show
    your pad's own button names, and Settings → Controller lets you rebind every one.
- **Rooms**: make a place (a living room, a rooftop, a character's bedroom) with a name, a description and a backdrop (your own
  image or a built-in scene), set a dorm in it, and the characters know where they are while the chat shows the room behind it.
  Make the room first and the dorm after ("Create & enter"), or add a room to a dorm you already have.
- **Playbooks**: give a story memory and rules. A playbook keeps **values** (trust, hunger, the weather: numbers, yes/no, text or a choice) with a note on what each means and
  what a number means as it grows, and **rules** that change them before or after each reply (when you say a word, every few turns, by chance, or when a value reaches a point;
  a rule can even ask the model a question, with a plain-check fallback). The characters are told the values and what they mean, lorebook entries can become available only at
  certain states, and a playbook can offer starting scenarios. A chat runs one playbook at a time, from the character or chosen for the chat with **🎲 Playbook**. Regenerate
  replays a turn from the values before it, Continue doesn't move the story on, and editing a message doesn't re-run the rules. Four starters come with the app.
- **Write a novel**: beside Regenerate and Continue, **📖 Write a novel** asks what story you want (or lets the character pick a plot), its tone, point of view, number of chapters
  and how long each is, then writes it chapter by chapter in the chat. Scroll and read at your own pace while it keeps writing: the view only follows if you are at the very
  bottom, and a "Jump to latest" button waits for you. For a free model with a daily allowance, enter it in **Settings → Customization** (there is a "Free model, 40 a day" preset): the story
  is planned to fit what is left today, a few requests are kept back for chatting, and it stops after a finished chapter with a message that says why. Stop and **Keep going** work
  any time; every finished chapter is saved. The app has to stay running while it writes: closing the window asks whether to **keep writing in the system tray** (the window comes back when the novel is finished; on Linux desktops without tray icons just wait for it), or close and stop. On a phone the app has to stay open.
- **Moving backdrops (GIF)** are kept light: a GIF used as a room backdrop is saved at no more than about 854 pixels across, 8 pictures a second and 60 frames (your original file is untouched), with a still picture of its first frame. Only the backdrop of the chat in front moves, and only while the app is in front: small spots (room icons, cards, the map) and the app in the background show the still. Turning off Settings → Profiles → Decorations → Animate decorations and moving backdrops makes backdrops stand still too.
- **Your profile at the bottom of the side bar**: right-click it for **Quick settings** (theme, text size, animation, who you are playing as), **Switch accounts**, and **Hide profile**. A hidden account leaves the account list on the start screen (nothing is deleted) and is listed under **Settings → Profiles → Hidden accounts**, where it can be shown again (an account with a passcode asks for it). Hiding your only account offers to create another account or use the guest space. Hiding keeps an account out of sight; a passcode is what locks it. The sections of the side bar (recent chats, favorites, most used, picture frame) can be renamed any time: double-click a section's name or press its ✎, or use Settings → Customization.
- **Folders for lorebooks and playbooks**: 📁 New folder on the Lorebooks and Playbooks pages. Folders can sit inside folders (four deep), are kept in name order, and things go in by dragging them onto a folder or with "Move to…". Rename with ✎ or by double-clicking, delete a folder without deleting what is in it (it moves up). Folders are in backups.
- **Going back and forward**: the Left arrow or Backspace goes back to the page before, and the Right arrow goes forward again (not while you are typing or while a window is open).
- **Personas are optional.** There is no separate "default persona": with none chosen, characters know you by your name. Anything written in the old "About you" box became a real persona.
- **Pathways**: build a place out of rooms. "Our house" can hold a kitchen, a living room and an attic (each with its own picture and
  description), and a room can lead on to other rooms by **exits**: one-way pathways, up to three per room (the garden gate leads to the street and the
  alley). Rooms can lead on to more rooms for as long as you keep connecting them; a room is a dead end only when you haven't connected an exit.
  In a chat, the **➜ Go to…** menu next to the message box walks the story along the room's exits (and to the rooms around it in the same place):
  it is the same chat, the same conversation, with a line marking the move. The characters are told where they are now and where they can go next.
  On the Rooms page, the **Pathways editor** shows every room as a card with a round handle: drag from the handle onto another room to draw an exit
  (an arrow; draw one back for a way home; a ✕ on the arrow removes it), and drag the cards wherever you like. Your changes wait as a draft until you press **Save pathways**
  (**Discard** puts it back the way it was saved). Dashed lines show which rooms are inside another room.
  **Worlds** are folders of connected rooms, kept apart from each other: group the rooms of a big place into a world, build more rooms into it, and attach lorebooks to it that
  apply to every chat in any of its rooms. Rooms, "part of" links and exits never cross from one world into another. Each world also has room for its **background lore**,
  written to be read: its **📖 Read about this world** page shows the lore, its rooms (start a dorm in any of them) and the lorebooks that apply, so you can read up before diving in.
  Rooms also have a **gallery**, like characters do: up to 24 pictures with captions that show what the place looks like. Captions are told to the characters as details of the room, and any picture can become the backdrop. Anywhere a room, a world or an emoji takes a picture you can upload a file or **paste a picture link** and the app copies it: a room's backdrop (while making or editing it) and its gallery pictures, and new emoji and stickers (Settings → Customization → Emoji & stickers, converted like an upload). A **world has a cover picture** too, chosen while making the world or later in its panel (a file or a link), shown at the top of its overview, kept with profile backups, and deleted with the world.
  A world can also bring a **persona** (it stands in for yours only while a chat is in that world), a **playbook** (used when neither the chat nor its characters choose one) and **standing instructions** (told to the characters after their own instructions, which win if they disagree). The chat shows a line saying what its world brings. It only ever adds to what a character has. A world can also have a **prompt shelf**: saved prompts that sit first in the Prompts menu while you are in a chat in that world. In a chat you can press **Use mine here** to play as your own persona instead of the world's, for that chat only.
- **Profile decorations**: dress your profile and your characters. A **nameplate** (an animated strip behind a name), an animated **profile background** and an
  **avatar wreath** (a frame drawn around a picture), filed by collection (Classic, Kawaii Boba Tea, Lunar New Year, Anime) with filters and one-click themes, plus a
  2 to 4 letter **name tag** with a colour and a symbol. Your own show at the bottom left of the side bar, where your profile sits, and on your profile card
  (Settings → Profiles → Decorations). Each character wears theirs in the characters list and on their chat pictures; choose them in the character's editor, or switch on
  **Let the model choose decorations** and characters that have none get ones that suit who they are (never replacing a look you chose yourself). All the art is
  drawn in the app with small animations, a still version is used when animation is off or your device asks for less motion, and nothing is downloaded.
  **Holiday sets open by the calendar**, every year, with nothing to download: **Vibrant Pumpkin** and **Gobble Gobble Turkey** (Thanksgiving: from a week before the fourth Thursday of November to a week after), **Cosy Christmas** and **Santa & Sparkle** (18 December to 6 January), and **Hanukkah** with a set for each of the eight nights (the hanukkiah in each one has that night's candles lit; night 1 opens the evening it begins, worked out from the Hebrew calendar). Each set has three nameplates, three profile backgrounds and three avatar wreaths (Hanukkah: one of each per night) and themes that wear them together. Outside its window a set is a blurred teaser with the date it opens and cannot be picked; a "Next up" line appears when one opens within six weeks. What you are already wearing stays on when a season ends, and the model never dresses a character in a closed set. Changing the device's date reveals a set early, which only affects looks. Details in [docs/holiday-calendar.md](docs/holiday-calendar.md).
  **Your own decorations**: under Decorations, **Add my own decorations** brings in nameplates, profile backgrounds and avatar wreaths from a `.asdeco` pack (the same format Anti-Social and Sudo Make Art use, see [docs/asdeco-format.md](docs/asdeco-format.md)), or from a lone SVG, PNG, GIF, WebP, JPEG or a short MP4/WebM clip (the app picks the kind from its shape; a video becomes a strip of frames). You see what is in a file, choose what to add, and they join the picker as **My decorations** and work for your profile, your characters and your rooms. **My decorations** lists them with Delete and **Export all as a pack**. They are private to your profile and travel with backups and Wi-Fi transfers. Every file is rebuilt from an allow-list on the way in (no scripts, links or anything that could run), and the art is only ever drawn as a picture. Up to 120 in your library, 40 per pack.
- **Your own 3D rooms**: in a room's settings, import a house or room model (`.glb`, `.gltf` or `.fbx`, or a Unity package, `.unitypackage`, for example one from Booth). It replaces the built-in 3D room in chats set in that room.
  The app finds the floor, centres the model and works out where she can walk: she wanders, uses her phone and stretches there, and steps around the furniture (a bed, desk or window are only in the built-in room). Set the size, turn and height if it doesn't sit right.
  Each model has a sharing mark, **Not allowed to share** (the default) or **May be shared**. Only a model you mark as shareable goes into an exported profile file; the room itself is always exported, and the export tells you which models it left out. The mark is your own declaration, the app can't check a seller's licence. A Unity package is opened inside the app: the room model is taken out, the pictures its materials use are put back on, and it is saved as one `.glb`. If the package has several models you choose which one is the room. A package over 4 GB, with not enough free space on the device, with a room over about 1 GB, or with no single room model in it (only separate props in a Unity scene, or only formats like `.blend`) is refused with the reason. Unity shaders and baked lighting are not carried over, so rooms look flatter than in VRChat.
- **Decorations**: a library of 3D props (furniture, plants, food…) for decorating rooms. Import a Unity package full of props and tick which models to keep, or add a single `.glb` or `.fbx`. Each decoration has a sharing mark, **Not allowed to share** (the default) or **May be shared**: only decorations marked shareable go into an exported profile (the export tells you which it left out, and ejecting removes the others from the device). Placing decorations in a room comes in the next version.
- **Text size**: a slider in the chat itself (next to the other chat options) and in Settings → Customization makes the roleplay text bigger or smaller, from 80% to 200%, with a sample. It is kept on the device.
- **Prompts**: saved pieces of text for roleplay (a mid-chat instruction, a style reminder…). **Prompts** in the side bar opens as a drop-down, so the chat you are in stays open. Press and hold a prompt and drag it into the chat to send it as your message at once; if you have already typed something, the prompt is added to your message box instead, so you can add to it and send it yourself. Click a prompt to put it in the message box (this is also how it works on a phone, where dragging isn't available). Add, edit, copy and delete prompts from the same drop-down; they are per profile and are in backups.
- **Side bar extras**: the empty part of the side bar, under Prompts, holds **Recent chats** (the latest five, with a Show more), **Favorites** (every character you've marked as a favorite, with no limit: press ＋ to tick as many as you like, or use the ★ on a character; click one to open your latest chat with them), **Most used** (the characters who have written the most messages, with their counts) and a **Picture frame** (a framed picture for looking at; click the pencil to choose who hangs in it, and they stay there until you change it, or leave it on whoever you talked to last. Clicking it opens your chat with them, showing the picture they wear in that chat). Each section can be folded away, and Settings → Customization switches any of them off. Kept on the device; hidden on a phone.
- **Character gallery**: besides their main picture, a character can have a gallery of pictures, GIFs and short videos (in the character editor, under Avatar). Choose how a chat uses it: **keep the main picture**, **change randomly after each reply**, or **match the mood of the reply**. For the mood mode, click the faces under each picture to say which moods it shows (calm, happy, laughing, loving, embarrassed, smug, surprised, scared, sad, angry, thinking, sleepy). After each reply the app reads it for feelings (actions like *blushes*, words like "furious", emoji) and shows the picture that fits; if none is tagged for that mood it falls back to a calm one, then an untagged one, then the main picture. The new picture shows on the stage and on the latest message and is remembered for that chat. A 3D character stays 3D on the stage. Galleries are part of profile backups.
- **Scroll bars**: the strip you click and drag is wider than it used to be, and its handle gets thicker and brighter when the pointer is on it or within about two thirds of an inch of it, so it is easy to find and grab. Under Settings → Customization → **Scroll bars**, turn **Wider scroll bars** off to go back to the thinner size (the handle still lights up near the pointer). Kept for your profile (each profile and the guest space has its own); touch screens are left alone.
- **Add to Steam** (desktop): under Settings → Customization → **Steam**, press **Add to Steam** to put Desktop College Dorms in your Steam library as a non-Steam game, so you can start it from Steam (and from a Steam Deck). It adds one shortcut to Steam's own list for the Steam account you choose (the first time it keeps a copy of Steam's file next to it, as `shortcuts.vdf.dorms-backup`) and changes nothing else in Steam. Steam has to be closed while it does this, because Steam rewrites that list when it closes; the app says so if Steam is running. **Update in Steam** points the shortcut at the app's new place if you moved it, and **Remove from Steam** takes it out again. It finds Steam in the usual places (and the Flatpak version on Linux). Not on phones.
- **System tray** (desktop): under Settings → Customization → System tray, choose to put the app in the tray when you minimize the window, and/or keep it running in the tray when you close it. Its icon has a menu: **Open**, **Tokenator**, **Dorms (chats)**, **Characters**, **Gallery**, **Settings** and **Quit**, and clicking the icon shows or hides the window. Starting the app again always brings its window back, so a desktop that hides tray icons can't leave it stranded. If your desktop has no system tray, the choice says so and nothing is turned on (on GNOME, tray icons need the AppIndicator extension). Not available on phones.
- **An emoji and sticker library you can arrange**: Settings → Customization → Emoji & stickers is now a grid. **Drag** a picture onto another to put it in your own order (the order is kept), **drag it onto a folder** (a folder card, or a step of the path above the grid) to file it, and make **folders inside folders** with **＋ New folder**: a folder card has ◀ ▶ to reorder it, ✎ to rename it and 🗑 to take it away (what was inside moves up; nothing is deleted), and you can drag one folder onto another to nest it. Give each picture **tags** (click a picture to edit it: name, meaning, tags, where it works, its folder), search by name, meaning or tag, filter by tag, and select several (Ctrl/Shift-click) to move, tag, hide or delete them together. The library holds up to 500 emoji and 300 stickers. The chat's emoji button gets a search box and a folder filter once you have more than a dozen. **Characters only know about a limited number** (up to 60 emoji and 24 stickers, in your order) because each one costs space in their prompt; untick *Characters know about this one* to keep a picture out of it. Folders, tags and the order travel with backups. **🌐 Browse emoji.gg…** (next to Add files) looks through [emoji.gg](https://emoji.gg)'s public list of about 5,000 emoji: search, pick a category, show only animated ones, order by most liked or newest, and **Save as emoji** or **Save as sticker** (or double-click for an emoji) into the open folder. Each picture shows who made it, and a saved one keeps its creator's name and where it came from. The pictures belong to their creators, so check emoji.gg's terms before using them anywhere public. The list is fetched only when you open that window and kept on this device for a day (the app never bundles it), previews and saves go through the app (nothing about you is sent), and adult (18+) pictures are hidden unless you switch them on.
- **Emoji and stickers from any picture**: under Settings → Customization → Emoji & stickers, add a PNG, JPG, WebP or GIF of any size (up to 40 MB) and the app turns it into an emoji for you: it is shrunk to fit 128 pixels and centred on a see-through square (a sticker fits 320 pixels and keeps its shape), never stretched or enlarged, and a picture that is already small enough is kept exactly as it is. An animated GIF stays animated: every frame is shrunk, and if it is still too heavy (an emoji is at most 512 KB, a sticker 3 MB) frames are thinned out and then the picture made smaller until it fits (a very long or very detailed animation may be refused with a message). A GIF with only one picture in it becomes a PNG; an animated PNG or WebP uses its first picture.
- **Characters list**: a members-style list on the right (it opens by itself on a wide window; the arrow at its top hides it and a small tab brings it back). Every character has a round avatar and a light: **green** when the model that answers for them is up (a local model is always green), **amber** when the server is up but needs attention (the key was refused, or it is limiting requests), **red** when it can't be reached. It is checked when you open the app, every minute, and when you change the model. A character can also have a **status** above their name, what is on their mind, written by your model in their voice (click a character and choose New status), or by you (Write status). **Let characters write their status** lets them do it by themselves for the ones in view; it is off by default because it uses your model, and tokens on a paid one.
- **Your layout**: hold the wall between the side bar and the middle (or between the middle and the characters list) with the left mouse button and drag it to make a panel wider or narrower; double-click the wall to put it back. Hold a side bar item and drag it to put the side bar in your own order (Alt + the up and down arrows work too; Prompts stays at the bottom). Settings → Customization can reset the order. These are kept on the device.
- **Background music**: pick an MP3 (or another audio file) from your computer for a room or a dorm. It plays quietly on a loop while you
  are in a chat there, with pause, mute and volume. A dorm's own music is used instead of its room's.
- **Mechanics** (🧩 in a chat): optional story layers you switch on or off per chat. Import a `.bundle.json` pack (an affection and trust
  tracker, a relationships panel, a status panel, a phone…): its notes join the prompt, its numbers move with keywords and with what the
  character writes (hidden `[affection: add 3]` lines are removed before you read the reply), and you can watch or adjust them.
  Nothing is forced on a chat. A pack's own custom screens are not run; the app shows its values in built-in panels instead.
- **Phone mode** (📱 in a chat): the same conversation as a texting experience: a phone with message bubbles, and replies written and
  shown as short texts.
- **Character folders**: optional folders in the library, and folders can nest, so you can keep a "Canon character RP" folder with a folder per series inside it,
  and each series' characters inside that. Drag characters or folders onto a folder (or onto the path at the top), or use ⋮ → Move to folder / Move folder…; rename a folder,
  give it its own picture, or let it borrow the picture of one of the characters inside it (**Use a character's picture**). Deleting a folder never deletes anything: its characters and subfolders move up one level.
  **My order** (the default sort) lets you drag a character's card to wherever you want it, in the top level and inside any folder; the left or right half of a card decides whether it lands before or after it. On a touch screen use ⋮ → Move earlier / Move later.
- **Position your pictures**: choosing an avatar opens a window where you drag and zoom until the face is just right (with previews of the
  card, round avatar and banner). The framing is saved, can be changed later (⤧ Position), and is used everywhere the picture appears.
  Library cards are bigger too.
- **Lorebooks**: a Lorebooks library (import SillyTavern world info or a card's book), attached to any number of characters, working
  together with the book inside a card. **More initial messages** sit in the main editor, and you pick which one opens a new chat.
- **Notes**: a page for writing with no length limit, like a card's creator notes but always a click away. Saves by itself; search and pin. Drag the edge of the list to change its width, and drag the bar under the writing area to change its height (arrow keys work on the bar; double-click puts it back). Both are remembered on this device.
- **Chub-style character editor**: tagline, in-chat name, tags, description, first message, scenario, example dialogs,
  live token counts, alternate greetings (as swipes), system prompt, post-history instructions, character's note with depth,
  and an embedded lorebook (keyword / regex triggers). Everything stays editable after creation.
- **Character card import and export** (V1, V2 and V3; JSON and PNG). Import is deliberately forgiving: wrong types and missing
  fields never cause an error, unknown fields are kept and written back, so round trips lose nothing. Tested against cards written by
  independent tools (tEXt, zTXt and ccv3 chunks, non-Latin text, loose JSON, SillyTavern-style lorebooks).
- **Chats**: one-on-one, group chats, and channels inside dorms. Swipe, regenerate, **continue** (ask the character to keep going and extend the same message), edit and delete messages.
  Turn order: take turns, random, or reply when named.
- **Bots talking to each other**: optional per channel, off by default, with a pace and an automatic stop after N bot-only turns
  so an unattended channel can't drain your battery or API credit.
- **Built-in local models** with a hardware-aware downloader (resumable), or bring any GGUF. GPU acceleration through Vulkan,
  falling back to CPU automatically.
- **Cloud and other APIs**: OpenAI-compatible, Anthropic, or **Other API**: save any number of custom endpoints
  (OpenAI-style or Anthropic-style) with your own base URL, model, auth style, extra headers and extra JSON body.
  Works with OpenRouter, Groq, Together, Mistral, DeepSeek, xAI, Ollama, LM Studio, and anything new that speaks one of those formats.
- **Local profiles, guest mode and Eject**: keep several people's (or personas') characters, chats, settings and API keys apart on one device, each with an optional passcode, or just hop in as a guest with nothing tied to a name. **Eject** saves a profile to a verified file and takes it off the device (not a delete: import the file here or on another device to bring it all back). A guest space can be turned into a profile later. Everything is local; there is no online account.
- **Privacy**: no online accounts, no analytics. Remote traffic is HTTPS (TLS via rustls) from the Rust backend, so keys never touch the web view.
  Keys go in your OS keychain, or a private file if none exists. See *Settings → Privacy*.
- **Hostile cards are contained**: an imported card's own system prompt is demoted to lower-priority notes until you trust it, and the web view can't read your database or keys. See [SECURITY.md](SECURITY.md).
- **Tokenator, a helper for character cards.** In the character editor, the **✂️ Tokenator** button shows how many tokens each part of a card uses (an estimate), against a budget (Tiny 400, Small 800, Normal 1500, Large 3000, or none; one is suggested from your context size), and lists sentences that are said more than once. **Make shorter** offers a trimmed version of a field next to the original, and **Help me write** drafts a field from your rough notes. Nothing changes on the card until you accept it, and you still save the card as usual. Tokenator also writes **prompts**: in the Prompts menu, the ✂️ button (or the "write it for me" box inside the prompt editor) turns a rough idea into a title, label and text for you to accept and edit. In the lorebook editor, **write entries for me** drafts a few entries (a name, trigger keywords and the facts) from a description of your world, and adds them after the ones you already have. In the playbook editor, **help me build this playbook** explains in plain words what a playbook is and drafts values (with ranges and what each number means) and the rules that change them; for a room, **describe this room for me** drafts a name, kind and description; and for a world, **help me map out this world** drafts background lore, a few rooms and which rooms connect, and makes the rooms for you once you accept (a room with the same name is left alone, and each room gets at most three exits). Everything is added to what you have, and nothing is saved or made until you press Accept; Accept then puts it where it belongs and saves it, with no copying and pasting. Counting works with no model; the writing helpers use your own model (built-in, cloud, Other API or network), so with a cloud model the card text goes to that provider, as it does when chatting. A very small model writes weaker suggestions, and shorter can lose a detail, so check each one.
- **Tokenator, in the side bar.** It is first in the side bar by default, and for people who already arranged their side bar it appears at the top once; like every other item it can be dragged anywhere, and the place you give it is remembered. A general helper chat that is not a character: ask it anything, or how the app works. The README, spec and security notes are built into the app, and when a question is about the app it looks up the few matching sections (so it works with an offline model too) and says which parts it read; questions that are not about the app use none of it, and a section about something planned is marked as not built yet. You can attach pictures, gifs and videos (a video is sent as a few still frames, no sound) and speak to it with the microphone (set up in Settings → Voice). It only sends a file to the model if the model can see pictures; for a model that can't, or that the app can't be sure about, it says so itself and does not send the file, so it can't make up a description, however many times you attach it. Drag a saved prompt from the Prompts menu onto the chat to give Tokenator a different personality: it changes how it talks, and it is still the same helper underneath, with the same honesty rules.
- **Transform, a library of changes to try on Tokenator** (new page, right under Tokenator in the side bar). A Transform is a name, an optional picture and a description of who someone turns into, and it works in one of two ways: **stay themselves, with this added on top**, or **become someone completely different** (the character's own description is set aside, which also uses less of the prompt). Save, edit, duplicate-check and delete them here, and **test any of them on Tokenator**, which plays the Transform in a small chat as your guinea pig, using what is in the editor right now (no need to save first); write (OOC) to talk to Tokenator itself. Transforms are included in profile backups with their pictures. **In a chat, type `/transform <character> <a saved Transform's name, or a description of who they become>`** in the message box (it is not sent as a message): the character is then that Transform for this chat only, nothing on the saved character changes, and a chip under the chat's title says who is transformed, with a **change back** button (or type `/transform <character> off`). There is also a **🦋 button** beside the message box: pick who (in a group) and which saved Transform, or type a new description there, or change them back, with no typing of commands. A description that is not a saved name is used as it is, in the stay-themselves way; in a one-to-one chat you can leave the character out. `/transform` on its own says who is transformed. The chat keeps its own copy of the Transform, so editing or deleting the saved one later does not change a chat already using it. Characters in a chat are told who they have become, so other characters react to it too. Tests use your own model, so with a cloud model the Transform text goes to that provider, as it does when chatting.
- **Open a card from another program.** `desktop-college-dorms --import-card card.png` (or just opening a `.png` or `.json` card with the app; Sudo Make Art's "Send to Desktop College Dorms" does this) imports the card into the open profile and opens it in the card editor. If the app is already running, the second start hands the card to the open window and exits. A card waits until a profile is open. Computer app only.
- **Move a profile over your home Wi-Fi.** In **Settings → Profiles → Wi-Fi transfer…**, one device chooses **Send** and shows a QR code, an address and a code; the other chooses **Receive** and scans the QR code (or types the address and code). The profile goes straight from one device to the other, encrypted, and never leaves your home network: no account, no server of ours. It is off until the Send screen is open, closes itself after 5 minutes, and locks after three wrong codes. The code can be anything you like, short or long, because the two devices agree a key from it in a way that a short code can't be guessed from a recording. The receiving device shows what arrived (the profile's name and how many characters, dorms, chats, messages and pictures) and only adds it, as a new profile, when you say so. API keys are not sent; add them again on the new device. A profile with a passcode asks for it before it is sent. It works in both directions, computer and phone.
- **Fewer Settings tabs.** Profile and Decorations are now **Profiles** (Decorations is a folded section), and Chat, Appearance and Emoji & stickers are now **Customization**. Chat and Appearance settings save as you change them.

## Coming soon

Ideas that are planned but **not built yet**. These are plans, not promises, and have no dates; the details are in [SPEC.md](SPEC.md).

- **Send one thing over Wi-Fi.** A **📶 Send** button on a character (in its editor), a persona, a lorebook or a note sends just that one item to your other device, the same way as a whole profile (same QR code, same encryption, only on your home network). The other device opens **Settings → Profiles → Wi-Fi transfer… → Receive**, scans the code, sees what arrived, and chooses **Add it** or **Discard**. It is always added as a new item and never replaces one you have; a persona's picture is not sent, only its words, and a note arrives unpinned. Saved prompts can be sent by the app but have no button yet (they live in a pop-up menu), and playbooks and worlds can't be sent yet. Still to come: a "refresh my phone" that sends only what changed. Two-way sync is not planned.

- **A built-in model on recent Android phones: built, not yet proven on a real phone.** The phone app now carries the llama.cpp engine (64-bit ARM, CPU only) and starts it the way the desktop app does, so Settings → Models on a capable phone offers a download button and a model can run fully offline. The app still checks your phone's memory, processor and free space first, and only offers models it can run (a phone that is too weak, or a 32-bit one, gets an explanation and no download button). It will be slower than a cloud model. CI proves that the engine is built and packaged into the app; whether it starts on a given phone, how fast it is and whether the phone gets hot can only be found out on a real phone, so expect to report back. See SPEC.md.

Have an idea of your own? Open an issue.

## Install

Grab a file from the [Releases](https://github.com/theStyleWithin/Desktop-college-dorms/releases) page.

| Platform | File | Notes |
|---|---|---|
| Linux (any distro, SteamOS, CachyOS, …) | `DesktopCollegeDorms_*_amd64.AppImage` | `chmod +x` and run. Bundles WebKit and the media framework |
| Debian / Ubuntu | `.deb` | |
| Fedora / openSUSE | `.rpm` | |
| Arch / CachyOS | AUR package files in [`packaging/aur`](packaging/aur) | hand-off, see below |
| Flatpak | manifest in [`packaging/flatpak`](packaging/flatpak) | hand-off, see below |
| Windows | `*_x64-setup.exe` | per-user installer, no admin needed |
| Windows (no install) | `*_x64_portable.exe` | one file; engine inside; data in a `DormsData` folder beside it |
| Android (Mobile College Dorms) | `MobileCollegeDorms_*_android.apk` | cloud / network models only (see limitations) |

**Steam Deck**: use the AppImage in Desktop Mode. The Vulkan engine uses the Deck's GPU.

First run: open **Settings → Models** and download a model (the app suggests one that fits your memory), or pick a cloud provider.
Then create or import a character and start a chat.

## Limitations (please read)

- **Android's built-in engine is new and runs on the processor only** (64-bit phones; no graphics-chip acceleration yet), so how fast it is depends on your phone. Phones that can't run a model get no download button; you can always use a cloud provider,
  or point *Other API* at a model server on your home network (Ollama, LM Studio, or this app on your PC).
- **Passcodes are a lock, not encryption.** A profile passcode keeps other people on the same computer out of your profile inside the app. It does not encrypt files on disk, and Eject/backup files are not encrypted either (they never contain API keys or passcodes). See [SECURITY.md](SECURITY.md).
- The built-in engine needs an **AVX2 CPU** (Intel Haswell / AMD Zen or newer, which includes the Steam Deck).
- Windows portable build needs the **WebView2 runtime** (already present on Windows 11 and nearly all updated Windows 10).
- Video avatars load into memory when played (library thumbnails play on hover), so keep them reasonably small.
- Battery-aware pausing isn't implemented; the per-channel pace and turn limit are the power controls.
- **Verification status**: the Linux AppImage, the portable (single-file) build and the whole app are covered by an automated end-to-end suite
  that drives the real packaged app (card import/export, editing, GIF/video/VRM, real model chat, channels with bots, downloads, cloud and
  Other API paths, local profiles with passcodes and lockout, profile isolation, and the export / eject / import round trip, and the live 3D viewer). The author tests the **Linux AppImage and the Android app**; the **Windows installer and portable build are built by CI but are not tested by the author**.
  If your graphics drivers can't run WebGL, the app notices an unfinished 3D attempt on the next launch and
  shows a placeholder with a "Try again" button instead of repeating a crash.
  The Flatpak and AUR files are untested hand-offs.

## Build from source

Requirements: Rust (stable), Node 20+, CMake, a C++ toolchain, and on Linux the Tauri prerequisites
(`libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libdbus-1-dev …`, see the CI workflow for the full list).
For GPU acceleration also the Vulkan SDK / `shaderc` (otherwise the CPU engine alone is built).

```bash
npm ci
node scripts/build-llama.mjs      # builds the bundled engine(s); SKIP_VULKAN=1 for CPU only
npx tauri dev                     # run in development
npx tauri build                   # installers for your OS
cargo test --workspace            # unit tests
```

End-to-end tests (Linux; needs `xvfb`, `webkit2gtk-driver`, `tauri-driver`, `ffmpeg`, `pip install selenium pillow`):

```bash
tests/e2e/fetch_assets.sh ./e2e-assets
E2E_BUNDLED_ENGINE=1 xvfb-run -a python3 tests/e2e/e2e.py <app or AppImage> e2e-assets/fixtures e2e-assets/model.gguf ./e2e-work
# without E2E_BUNDLED_ENGINE the suite uses src-tauri/binaries/dorms-engine-* (a dev build)
```

## Project layout

```
crates/dorms-core   card parsing/export (V1/V2/V3, JSON+PNG) and prompt assembly; no UI dependencies; unit tested
src-tauri           Tauri backend: SQLite storage, engine management, model downloads, streaming API clients, secrets
src                 React + TypeScript frontend (three.js + three-vrm for 3D)
scripts             build-llama.mjs (bundled engine), package-linux-tarball.sh
packaging           Flatpak manifest and AUR PKGBUILDs (hand-off), desktop/metainfo files
tests/e2e           end-to-end suite driving the real app through WebDriver
.github/workflows   CI that builds every package and runs the suite against the AppImage
```

Your data (database, images, models) is in the app data folder (Settings → About shows the path), or beside the executable
for the portable build. Copy that folder to back up or move everything.

## Packaging hand-off

The Flatpak manifest and AUR packages are ready for someone else to submit; the project owner **has given full consent** for
anyone to package and publish this MIT-licensed app, no need to ask. Every release comes with a **hand-off bundle** (`desktop-college-dorms-packaging-<version>.tar.gz`) holding the Flatpak manifest and the AUR packages with that version and checksum filled in, and step-by-step instructions for whoever submits them. Details in [`packaging/README.md`](packaging/README.md).

## License

MIT, see [LICENSE](LICENSE). The bundled engine is [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT).
See [SPEC.md](SPEC.md) for the original design notes.
