# Changelog

## Unreleased

- A library from GitHub with a `version_header` is fetched with the repository's copy of that file. Every install from GitHub said `is not in the library yet` of a file that was there: it was left out of the download, since an install writes it, and the check of the library then missed it. What was installed was right.

## 1.6.0

- A library in a folder of a GitHub repository, one of several the repository holds, installs as `owner/repo/folder`, with `@ref` after it as before, or by the address a browser shows for the folder, `https://github.com/owner/repo/tree/main/folder`. Only that folder's files are fetched, and it lands as a library at the top of a repository of its own would. The record keeps `owner/repo/folder` as where it came from, so the window's check for a newer version reads that folder too. A path of three parts that is not on disk, `a/b/c`, is now asked of GitHub, and when GitHub has none either, the error says there is no such folder here as well.
- `requires.libraries` takes a folder of a repository, `owner/repo/folder`, and a folder beside the library that needs it, `../folder`. A folder beside it comes from where that library came from: from the disk next to its own folder, or from its repository on GitHub, at the commit it was fetched at. It cannot climb out of that repository, and takes no `@ref`.
- A folder's name in a requirement can hold `*` and `?`, so that any of several libraries will do, such as `../core-*` for a core library made once for each microcontroller. A library in the project, or on the same command line, that comes from a folder it matches, or has its `name`, meets it. When one has to be had, the folders it matches that hold a `libnima.yml` are found, on disk or in GitHub's list of the repository's files: the only one goes in, and of several the user picks one, or the run stops and names them, since one taken at random could be for another board. One in the project that is too old is updated from the folder it came from, with no question: that folder, or else the only one of the same name, as when it came from another copy of the repository. A requirement with a wildcard in its last folder's name gives `name`.
- `--lint` says when a requirement of a folder is in a file without `requires.libnima: 1.6.0`. An older libNIMA refuses the line as written wrong, and with it says to update instead.
- `variants` in libnima.yml: a library made for several chips or boards gives what each has of its own in a variant, and one variant goes in, so one core library serves every microcontroller instead of a folder for each. A variant gives what the top of the file gives, but `name`, `version`, `version_header`, `repository` and `requires.libnima`, and it is added to the top's: a list to the list, a mapping key by key, and anything else both give is refused. The first install asks which variant, the record keeps the answer for the next, and `--variant nrf54l15` takes one without asking or changes it, the other's files going. The only variant goes in with nothing asked, and of several with nobody to ask the run stops and names them. A library that comes in as a requirement is asked about the same way. A library from GitHub comes with the files of every variant, so the answer needs no second download. `--lint` checks the file with each variant, and says when it has variants without `requires.libnima: 1.6.0`, since an older libNIMA would install none of a variant's parts.
- A list of libraries: the `libnima.yml` at the top of a repository of several can name them with `libraries`, as `./folder` beside it, `./core-*` for every folder that matches, or another repository, `owner/repo` or `owner/repo/folder`, and give none of a library's keys. `libnima owner/repo`, or the repository's folder on disk, then lists them with their versions and asks which to install, and each one picked goes in as if it had been named: a folder by its path, and one of the repository as `owner/repo/folder` at the list's ref, so that all of them come from the same commit. With nobody to ask, the run stops and names them. The window shows a list's libraries with a box to tick for each, and **Add ticked** puts each on the list to install. `--lint` checks a list against the folders beside it, and the JSON Schema knows the form. A list read as a library, as a requirement that names the repository's top would, says what it is.

## 1.5.0

- `version_header` in libnima.yml names a .h file that libNIMA writes from `version`, such as `src/ee24_version.h` with `EE24_VERSION_MAJOR`, `_MINOR`, `_PATCH`, `EE24_VERSION_STRING` made from the three, and `EE24_VERSION`, one number to compare in `#if` with `EE24_VERSION_OF(4, 1, 0)`. Every install and update writes it from `version`, whatever the repository's copy says. The editor writes the repository's copy whenever it saves libnima.yml, so the library builds without libNIMA too, and `--lint` says when that copy is missing or says another version.
- `version` in libnima.yml is the library's version, written there only, and comes ahead of the `@version` tag of the first header, which is read only for a library without one. `--lint` says when the two differ. New writes `version` from what the folder says.

## 1.4.2

- A USER CODE section that still holds what the library had there takes what the new version has on an update, and only one the project changed is kept. A library's own code in its sections, as an add-on generator writes it, never reached a project again once installed: each update kept the project's old copy, said "your USER CODE" of it, and the build used the old code. The record now keeps what the library had in each section of each file, so the next update can tell. A project last installed by libNIMA 1.4.1 or older has no such record yet: its sections are kept, and each that differs from the new version is named, with how to take the library's.
- "Kept your USER CODE" names only sections that hold something other than the new version has there.
- An update or an uninstall that removes a library file saves it first only when one of its sections was changed by the project, not for the library's own code in them.

## 1.4.1

- The Welcome tab stays first, and a Project tab comes beside it once a project is open. The one tab turned into the project before, and the Welcome page was gone until the project was closed.

## 1.4.0

- The welcome page has a Donate card at the right: PayPal and Ko-fi, each with a QR code for a phone and a link that opens in the browser.
- A USER CODE section whose name has spaces, as CubeMX writes `/* USER CODE BEGIN MspInit 0 */` and `Private defines`, is kept on update. Only one-word names were read as markers: the text in such a section was taken for a hand edit, saved beside the file and replaced.
- An extra changed by hand keeps its USER CODE sections, as a header or a source does, such as settings in a script or a CMake file a library ships. It was saved beside the file and replaced whole. One as the last install wrote it is still replaced as it is, so a README whose example shows the markers is not read as holding your text.

## 1.3.2

- A folder a library names, such as `tools` in `extras`, comes whole from a private repository. With a token every file comes from GitHub's API, which answers a folder with a list of what is in it: that list was written as a file named `tools`, and a run step running `tools/keygen.py` found nothing there.
- A folder that GitHub's list of the repository's files cannot be had for, without a token once its 60 requests an hour are spent, stops the download, saying why and what to do. It was passed over without a word, and the library went in without it. The list is asked for again when the connection drops.
- The note that the template of a `once` file changed since the file was made compares with the template the file was made from. It followed the last install's: the next install said nothing, and one that brought the first template back said it changed.
- In the window, the answer a yes or no question takes when nothing is typed, Yes for a run step, has the focus, so Enter and Space both give it.

## 1.3.1

- The menu text size starts at 13 pixels again, as before 1.2.0, where nothing is zoomed, and View > Normal menu text size goes to 13. A size chosen in Settings stays as it is.

## 1.3.0

- A Zephyr library can include its devicetree in the application's overlay: `zephyr.project.overlay` lists the files, such as a `.dtsi` that a `once` file puts in `boards/`, and libNIMA writes a block of `#include` lines, marked with `//`, into the overlay, each line naming its file from the overlay's folder. A file alone goes into the application's one overlay, into `app.overlay` when it has none, or into those picked when it has several, asked once for every library of a run; a `from` and a `to` name the overlay in full, or every one a wildcard matches. `--overlay`, and the window's This project dialog, say it in place of what the libraries say. A file the overlay includes already, or one that is not there, is written commented out, with why. An update keeps the lines where they are, and an uninstall takes them out. An option brings its own. A library using it asks for `requires.libnima: 1.3.0`.
- A question can offer a list to pick one or several from: on the command line by a number, several as 1,3, a name, a part of one, a wildcard, or * for all, and in the window with a search and a box to tick for each.
- A library's blocks in `CMakeLists.txt` stay where they are: the one adding its Kconfig fragment to `EXTRA_CONF_FILE`, and its groups of `zephyr.project.cmake` and `esp32.project.cmake`, were taken out on every install and put back right above `find_package(Zephyr)` or `include(project.cmake)`, or at the end, below every other library's. The order followed the last install, and with it which fragment's line won, and an install that changed nothing still wrote the file and left a `.bak`. A block on its side of the line is now written again in its place, one you moved stays there, and one on the wrong side is still moved. An ESP-IDF group of `after-project` goes below `project()`, where the project's targets exist.
- A requirement written `owner/repo`, `owner/repo@ref`, or as a `source` with no `name`, is met by a library in the project, or on the command line, that comes from that repository, whatever it is called: by the `repository` of its `libnima.yml`, or where it was fetched from. It is no longer fetched again over it, nor put back to an older version, and the record's `needs` names the library as it is installed, so an uninstall keeps it while another needs it, in a project 1.0.0 recorded too.
- `--check` works out `requires.libraries` as the install does, fetching what the install would, and says NO, exit 1, where the install would be refused: a library that cannot be had, one too old, one given twice, or one an installed library needs a newer version of.
- A required library that is installed but too old is named with its version, `core 0.1.0 is the one in this project`, and is no longer said to be missing.
- `--run`, `--no-run`, `--with` and `--without` reach a library that comes in as a requirement; a name no library of the run has is still refused, by `--check` as well.
- A requirement is said by its name and minimum, `gcore >= 0.2.0`: a ref is no version, and is said only where it is fetched from. The advice for a machine without the internet names the zips as GitHub's Download ZIP names them, after the repositories.
- An install or update that would close a circle with libraries already in the project is refused before anything is written, and libraries that need each other, named together after `--uninstall`, go out together.
- One library given twice in one run is refused, by `--check` as well, rather than the first taken without a word.
- An uninstall offers to take out a library only when it came in for the one taken out, never one installed on its own, nor one the same run takes out.
- An install below the version an installed library needs is refused, naming that library; going back to an older version that nothing objects to goes in, and is said.
- An address on a host other than GitHub is refused before anything is fetched, rather than fetched from GitHub as the same owner and name; an SSH clone address of GitHub, `git@github.com:owner/name.git`, is read as `owner/name`.
- A zip that cannot be read, an incomplete download above all, is said to be one, no longer to hold no `libnima.yml`; a fetch that fails gives one hint, with this run's zips.
- A misspelt key inside an entry, a run step, a `once` or `extras` entry, a `headers` or `sources` mapping, a requirement, a peripheral, an option or a setting, is refused by `--lint` and the install, by name and line. One at the top of the file is still only said, so a newer file still reads.
- `--lint` refuses what every install refuses or breaks: a `once` file or an extra with a `root` on a file libNIMA edits, a file of the library's where its Zephyr module goes when it ships none of its own, a library that needs itself, and a name no folder on every computer can have, such as `con` or one ending in a dot.
- The JSON Schema takes `zephyr.symbol` with a note, the mapping form of a requirement, and an option's `{from, to}` files, asks for headers or sources, and refuses a misspelt requirement key.
- `--lint` says when a library's version is not three numbers, or it has none, and when `version:` says another than the `@version` tag; a requirement it cannot meet says what is wrong with that version.
- `requires.libnima` is read before `platform` everywhere, so a library for a newer libNIMA gets the message to update even when it names a platform this one does not know.
- `--lint`, `--schema` and `--convert` refuse an argument they would leave unused, and a folder given before `--lint` is the one it reads, named in its verdict; `--ref` with nothing fetched from GitHub is refused.
- `--conf` takes only a `.conf` file of the application: no file of sysbuild's, `sysbuild_<suffix>.conf` and `sysbuild/` among them, no other file, nothing outside the application. A once file of the library's is refused by `--check` as by the install, and neither is offered by the question.
- `--check` of a project lib-installer left checks it as the install will, moved over, on a copy, and writes nothing; a run keeps one `.bak` of each file it changes, the file as it was before the run, moving over included, and names it.
- An install that changes nothing leaves `.libnima.json` as it was, and a file that holds what the install has for it already is left as it was, said to be the same.
- An install and an uninstall give back to the byte a file whose last line had no line ending.
- An uninstall says when a change of the user's inside a block went with it, and which copy keeps it; it names each copy by its path from the project's folder, calls the module's USER CODE it saved the user's, and takes out an empty `modules/`.
- `--uninstall` where nothing was installed says so, with `--platform` or without.
- An update says once when the template of a `once` file it keeps changed since the file was made.
- `--check` says CHECK when a block was changed by hand, as the install writes it again.
- The exit codes are in `--help` and the README, and `--check` exits 1 when it says CHECK or NO.
- Every run names the platform and what told it; errors and warnings about `libnima.yml` name its line, with forward slashes; the Kconfig file taken with nobody to ask is said; a library with no kind shows none; an unknown option is said of the libraries by name; a run whose step failed no longer ends with Done.
- The window's libnima.yml tab no longer says of a title, or of a line with its note, that it is no key libNIMA reads, as it did of every note in a plain list, `- BT: on`, and of a title with a dot in it, such as `For gled_config.h`. A misspelt key of a row under a title is offered the right one.

## 1.2.0

- Two text sizes, as in terNIMA and bleNIMA. The menu text size is for the menus, tabs, buttons and dialogs, which grow with it; it starts at 16 pixels, a quarter bigger than the 13 they were, and 13 in Settings gives the old size. The text size is for the libnima.yml editor and the run's report, and starts at 13 as before. Both are in Settings and in the View menu: Bigger text, Smaller text and Normal text size (Ctrl+=, Ctrl+-, Ctrl+0), and Bigger menu text, Smaller menu text and Normal menu text size.
- The menus follow terNIMA and bleNIMA: Settings... is in the File menu with Ctrl+, (Cmd+, on macOS), no longer in Tools; the View menu starts with the command palette and ends with the text sizes and the theme (System theme, Dark theme, Light theme); on macOS File ends with Quit libNIMA, Cmd+Q.

## 1.1.0

- A git repository inside the project is no longer installed where it stands, which removed its `.git` and with it its history: the run stops and says to install from a copy outside the project. A folder installed in place keeps its `libnima.yml`.
- A file of yours where a library's file would go in its folder is never written over: the install stops before writing anything and names it. An uninstall takes only what the record has as the library's.
- An extra changed by hand, the library's `README.md` or a tool it put in `tools/`, is saved as a `.bak` before an install replaces it, or an update or an uninstall removes it, as a source changed outside its `USER CODE` sections is.
- A run step that ran before is not run again by an update when its `unless` file is gone, with `--yes` or without, so a fresh clone without its key does not get a new one. `--run` still runs it.
- `--dir`, or the answer to the folder question, can no longer be another library's folder, or one inside or around it, whose module and files the new library wrote over.
- A library already installed is no longer installed into another folder as well, which left the first copy behind and out of the record: the run stops, names the folder it is in, and says how to move it.
- Every library of a run is checked against the project, and against the others of the run, before the first is written, so a run that is refused writes nothing.
- A `once` file can no longer land in another library's folder or on another library's file, and no install replaces a file made as the user's, nor does an uninstall remove one. `--lint` refuses a `once` file in the folder of the library itself or of one it names.
- `--dir` has to name a folder inside the project, however it is written, and not the project's own folder.
- A `--project` that does not exist is an error, and nothing is made. A folder that is no Zephyr application, ESP-IDF project or PlatformIO project stops the install before anything is written, and a library that went into no build is no longer said to be done.

## 1.0.0

- libNIMA replaces lib-installer: the same installer rewritten in Rust, with a window beside the command line.
- The window: open a project, see which platform it is and which file told, add libraries by repository, zip or folder, see each marked OK, CHECK or NO with the way to put it right, preview what an install would change on a copy of the project, install, update and uninstall. What a run does is shown library by library, each in a part of its own.
- An editor for a library's `libnima.yml`, as a form or as text, which are one file. New fills one in from what is in the folder. The text offers what can go at the cursor and says what a key is, problems come with a fix a click makes, and a summary says what the file comes to. It also converts an `installer.yml`.
- `docs/libnima.schema.json`, which gives other editors the same help on the file.
- `libnima --check`, `--lint`, `--convert`, `--schema` and `--gui`, and `--add-to-path` for the command alone.
- A project moves over from lib-installer, or from one of the five installers before it, on the first run. Its blocks and record keep their contents, and each file is saved first.
