# Asymptote and Cartesian

Two trainers for Pearson Edexcel, for Windows 11 and the web. **Asymptote** covers A-level (9MA0) and AS (8MA0) Mathematics. **Cartesian** covers A-level (9FM0) and AS (8FM0) Further Mathematics. This is version 1.6.1, FINALE. Run `dist\Asymptote.exe` or `dist\Cartesian.exe`, or make the installers with `release.ps1`.

**This folder is Cartesian's source and builds only Cartesian.** The two apps share most of their code; the parts only Asymptote uses are in its own folder, so skip the steps below that are for Asymptote. The build scripts make Cartesian here without `-Cartesian`.

Both come from one source. Cartesian is the same program built with the `fm` feature, which swaps the course, the question bank and the walkthroughs. Below, "the app" means either one.

- Asymptote has all 45 chapters of the four textbooks, with 250 sections. Cartesian has Core Pure 1 and 2 and all eight option modules, and students choose the options they study.
- Each section has a walkthrough, key facts, a worked example and practice.
- The window uses Microsoft's WebView2 runtime, which comes with Windows 11. Without it, the app opens in your default browser instead.
- The Windows app's window can be as small as 740 by 600. The web version also fits phones and tablets: below 700 pixels the rail becomes a bar along the bottom, and the calculator, notepad and questions open as sheets.
- It works without the internet. Only optional features use it: marking with Gemini, accounts and friends (below).
- **Ctrl+G** opens the calculator and **Ctrl+J** the notepad, on any screen.
- Movement is set in the app (**Settings > Movement**), whatever Windows is set to.

## Your progress

Everything is in `%APPDATA%\Asymptote`, or `%APPDATA%\Cartesian`. The two keep separate progress:

| File | What |
| --- | --- |
| `save.json` | The newest save, written after every change and read back to check it |
| `save.json.bak` | The save before it |
| `backups\` | One for each of the last 14 days you studied, and the last 6 made before a restore, import or erase |
| `backups\before-gauss.json` | Progress from before 1.3.0, which starts everyone afresh |
| `accounts\` | One folder like this one for each account signed in here |
| `secrets.dat` | The sign-in and the Gemini key, encrypted for your Windows account |
| `progress.json` | The save from versions 1 and 2. It is read once and never changed |

Each save has a number and a checksum. If the newest one is damaged, the app opens the newest good copy and says so. **Settings > Your progress** lists the backups, and saves or opens a file. Files move both ways between the Windows and web versions.

## Web version

`dist\web\asymptote` and `dist\web\cartesian` are the same apps as web pages. Each is a folder: open `index.html`, and keep `app` and `music` beside it. Without `music`, the page is silent. Any up-to-date browser will do: Chrome, Edge, Firefox or Safari. They run the same Rust code, compiled to WebAssembly.

- On a website, the page keeps a copy of itself in the browser (`sw.js`), so it opens quickly and without the internet after the first visit. Opened from a folder, it uses a packed copy of the engine instead, because browsers do not let such pages load one.

- Progress is kept twice in that browser: in two alternating local slots, and in a database that also holds the daily backups. Clearing the browser's data deletes both, so save a file as well.
- In Chrome and Edge, **Automatic file** keeps a file on the computer up to date after every change.

## Marking with Gemini

Explanations and proofs can be marked by Gemini against the app's own mark scheme. Gemini only says which lines were earned; the app adds up the marks, and the student can change them. Each person pastes their own key in setup or in **Settings > Marking with Gemini**. Do not build one in: anybody with a copy of the app could take it out and use it.

- Signed in, the key is kept in the account, in `saves/{uid}/private/keys`, and on no device. Only that account can read it through the app. Whoever runs the Firebase project can read everything stored there, so it should be someone the users trust.
- A guest on Windows has it in `secrets.dat`, encrypted for their Windows account. It moves to the account at the first sign-in.

## Friends

Friends, quests, parties, boosts, encouragement and chat are in `rust\ui\js\friends.js`. The rules that decide who can see or change what are in `firestore.rules`, and need publishing in the Firebase console before any of it works. Each person turns friends on for themselves.

- A friend sees a name, picture, XP level, rank, title, streak, number of levels beaten, this week's counts and whether someone is studying now. Never an email address, an answer or a mark.
- People find each other by an eight-character code, never by name or email. A friendship starts as a request, and only the person asked can accept it.
- Blocking deletes the chat and stops further requests. Reports, with the last few messages, go to the `reports` collection, which only the Firebase console can read. Whoever runs the project should look there now and then.
- Messages are stored as plain text. Whoever runs the Firebase project could read them, and the Friends screen says so.
- **Everyone** on the leaderboard (`leaders.js`) is a weekly list that people choose to join. It shows a nickname they type, their drawn picture, XP level, streak and XP for the week. The nickname is never taken from the profile, and uploaded photos are never sent. Each app has its own board. XP is counted on the student's device, so treat the board as a bit of fun.
- News is fetched every two minutes, every half minute on the Friends screen, and every eight seconds in an open chat, to stay inside the free plan.

## Discord

The Windows apps can show "Asymptote" or "Cartesian" on a Discord profile. Each has an application of its own at discord.com/developers, whose name is what Discord shows. Their Application IDs are in `discordId` in `rust\ui\js\accounts.js`, Cartesian's first. With an empty ID the setting is hidden. It talks to the Discord program on the same computer through a named pipe, and sends only what kind of thing is being done, the chapter's name and the XP level. Discord does not let ordinary web pages do this, so the web version cannot.

## Accounts

Accounts are kept in the Firebase project named in `rust\ui\js\accounts.js` (free plan, database in London). Both apps use the same one, so one account opens both. With `apiKey` and `project` empty, accounts are switched off and everybody is a guest. To connect a different project:

1. At console.firebase.google.com, create a project.
2. **Authentication > Sign-in method**: turn on Email/Password, and Google if you want it.
3. **Firestore Database**: create one in production mode, open **Rules**, paste in `firestore.rules` and publish.
4. **Project settings > Your apps**: add a web app. Copy its `apiKey` and `projectId` into `accounts.js`. These two are not secret; the rules are what protect the saves.
5. For Google sign-in on Windows: in the Google Cloud console for the same project, **APIs & Services > Credentials**, create an OAuth client of type **Desktop app**, and copy its ID into `accounts.js`. Copy its secret to the clipboard and run `.\google-secret.ps1`, which puts it in without showing it. `build-web.ps1` leaves both out of the web version.
6. For Google sign-in on the web, the page must be on an https website, because Google does not allow it for a page opened from disk. In the same **Credentials** list, create an OAuth client of type **Web application**, add the page's exact address to **Authorised redirect URIs** (for a page called `index.html`, its folder with the final slash and no file name, for example `https://name.github.io/asymptote/`), and put the client's ID in `googleWebId`. Email sign-in works either way. Each app's address needs adding. The two apps are hosted at `https://fecklespinetickler.github.io/asymptote/` and `https://fecklespinetickler.github.io/cartesian/`. The page works out its own address, so nothing in the code names it. Sharing one domain is safe: saves, sign-ins and offline copies are kept under each app's own name.
7. Build again.

Once accounts are on, the web version asks everyone to sign in. The Windows app still lets people stay guests.

## Building

`.\music.ps1` takes the sound out of the videos in `Videos\music` (or another folder, with `-From`) and puts it in `dist\music`. The videos are only read. Run it once, before the others. The recordings belong to their artists, so builds that contain them are for personal use.

`.\build.ps1` compiles the Rust code and writes `dist\Asymptote.exe`. Add `-Cartesian` for `dist\Cartesian.exe`, and `-Test` to run every check first. It needs Rust for `x86_64-pc-windows-gnu`, and uses no outside libraries.

`.\build-web.ps1` writes `dist\web\asymptote`, or `dist\web\cartesian` with `-Cartesian`. Add `-Quick` when only the screens have changed. It also needs `rustup target add wasm32-unknown-unknown`.

`.\font.ps1` draws the Asymptote Math typeface again from `src\font\glyphs.txt`. Run it only after changing that file.

`.\source.ps1 -To <folder>` copies Asymptote's source code on its own, or Cartesian's with `-Cartesian`: no music, saves or finished programs, and with the Google client secret taken out.

`.\release.ps1` packs an app into `release\`, or the folder given with `-To`, with an installer. Add `-Cartesian` for the other app. A Mac app cannot be built on Windows; on a Mac, use the web version.

| Where | What |
| --- | --- |
| `rust\src\edition.rs` | Which of the two apps is being built |
| `rust\src\course.rs`, `course\` | Books, chapters, sections, key facts, unlocks, rewards, Edexcel papers, specification references, grade boundaries (June 2026) |
| `rust\src\bank\` | 776 question types with mark schemes: 461 for Asymptote, and 315 for Cartesian in the files that start with `fm_`. The `death` and `hades` files are for those two exam difficulties |
| `rust\src\lessons.rs`, `rust\lessons\` | The walkthroughs, and a guide to every kind of question (`kinds*.txt`, `fkinds*.txt`) |
| `rust\src\arcade.rs`, `deals.rs` | The minigames |
| `rust\src\past.rs`, `rust\lessons\bounds.txt` | Past papers: which there are, where Pearson keeps them, and each year's grade boundaries. The papers themselves are Pearson's, so they are not included |
| `rust\src\setup.rs` | The installer. A copy of the app with "setup" in its file name asks for a few settings, writes them to the save, and installs itself. `--uninstall` removes it, `--quiet` shows no window and `--trial <folder>` keeps everything in one folder for testing |
| `rust\src\expr.rs`, `answer.rs`, `mathml.rs` | Reading typed maths, marking answers, setting maths on screen |
| `rust\src\quiz.rs`, `exam.rs`, `feedback.rs` | Baseline, practice, challenges and modes; mock papers and grades; exam feedback |
| `rust\src\game.rs` | Combos, daily quests, ranks, achievements, backgrounds |
| `rust\src\graph.rs` | The grapher: reading lines, drawing curves, regions, tables, sliders, best fit, points of interest |
| `rust\src\calc.rs`, `dia.rs` | Calculator, equations, tables, distributions and diagrams |
| `rust\src\state.rs`, `api.rs` | Progress and unlocks, and the commands the screens use |
| `rust\src\store.rs`, `server.rs` | The save format, and saving, backups and recovery |
| `rust\src\ai.rs` | Marking with Gemini: what to ask, and what the reply is worth |
| `rust\src\social.rs` | What friends see, boosts, shared quests, completed levels and past weeks |
| `rust\src\rpc.rs` | Discord's status |
| `src\rpc`, `rpc-art.ps1` | The pictures beside it, and what draws them |
| `rust\src\win.rs` | The window: see-through backdrop, full screen, WebView2, encryption |
| `rust\ui\index.html` | The one list of styles and scripts, in the order they load |
| `rust\ui\css\` | Styles, one file for each part of the app. `themes.css` has the colours and `small.css` the phone layout |
| `rust\ui\js\core.js`, `edition.js` | What every screen uses, and the differences between the two apps |
| `rust\ui\js\start.js`, `learn.js`, `course.js`, `practice.js`, `arcade.js`, `games.js`, `mocks.js`, `papers.js`, `progress.js`, `settings.js`, `profile.js`, `log.js` | One file for each screen or pair of screens |
| `rust\ui\js\questions.js`, `board.js`, `symbols.js` | Questions and their answer boxes, the maths board, every symbol it can type, and written answers with maths in them |
| `rust\ui\js\graph.js`, `calc.js`, `notes.js`, `shapes.js`, `panels.js` | The grapher, the rest of the calculator, the notepad and its shapes, and where the last two sit in the window |
| `rust\ui\js\cursor.js` | The mouse pointer |
| `rust\ui\js\motion.js`, `scene.js` | Movement shared by every screen, and the moving backgrounds |
| `rust\ui\js\music.js`, `sound.js`, `night.js` | The soundtrack, the sound effects, and night mode |
| `rust\ui\js\cloud.js`, `accounts.js` | Everything that uses the internet, and the account settings |
| `rust\ui\js\friends.js`, `leaders.js` | Friends, parties and chat, and the leaderboard |
| `rust\ui\js\me.js` | Profile pictures and greetings |
| `rust\src\web.rs`, `rust\web\`, `rust\ui\js\web.js` | Only for the web version: starting the engine, saving in the browser |
| `rust\src\tests\` | Checks for all of the above |
| `src\music\` | Takes the sound out of videos without re-encoding it |
| `src\native\` | App icon, and Microsoft's WebView2 loader |
| `src\font\` | The typeface: its shapes, and the program that turns them into a font |
| `installer\` | The installer used before 1.3.0 |
| `version-1\` | The earlier C# version, kept for reference |

Every question type includes its own independent check of the answer, which the tests run over many random versions.

To work on the screens, run `dist\Asymptote.exe --server-only --web rust\ui --data test\data --port 47821 --token dev` and open `http://127.0.0.1:47821/?t=dev`.
