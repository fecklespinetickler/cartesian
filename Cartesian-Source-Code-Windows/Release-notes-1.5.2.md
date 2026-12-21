# Asymptote and Cartesian 1.5.2 "Hypatia"

A small update that fixes Cartesian's baseline test.

## Fixed in Cartesian

- **Baseline test:** it works again. In 1.5.0 and 1.5.1 it always stopped with "Something went wrong with that."
- **Proof by induction** is no longer part of the baseline, because written proofs can't be marked automatically. The level opens once you have passed the levels before it.

Nothing has changed in Asymptote except the version number.

## Updating

- **Windows:** run `Cartesian-Setup.msi` or `Asymptote-Setup.msi`. It replaces the old version and keeps your progress.
- **Web:** replace `index.html`, `sw.js`, `manifest.webmanifest` and the `app` folder on your site with the new ones. The `music` folder has not changed.