# Asymptote and Cartesian 1.5.1 "Hypatia"

A small update that fixes problems in 1.5.0.

## Fixed

- **Full screen:** F11 now only makes the window full screen. To turn on focus mode, click its button.
- **Updating:** your course, colours and music setting no longer go back to the defaults.
- **Equation solver:** it finds answers it used to miss, such as `x + sin(x) = -3`. If an equation has a great many answers, it shows the ones from 0 to 2π.
- **Calculator:** very long sums inside sums stop with a message instead of freezing.
- **True or false:** extra presses no longer answer a statement you haven't seen.
- **Leaderboard:** changing your nickname twice in a row no longer shows an error.
- **Error clinic:** it only asks about the course you are taking.
- **Calculator and notepad:** they stay where each account put them.
- **Deleting an account:** nothing is saved online while the account is being deleted.

## Cartesian

- Discord now shows Cartesian under its own name.
- The loading screen has its own look: green, with axes and the curve from the Cartesian icon.

## Updating

- **Windows:** run `Asymptote-Setup.msi` or `Cartesian-Setup.msi`. It replaces the old version and keeps your progress.
- **Web:** replace `index.html`, `sw.js`, `manifest.webmanifest` and the `app` folder on your site with the new ones. The `music` folder has not changed.
