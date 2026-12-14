# FilePop

Open, mark up and edit files in one place. FilePop runs in a browser, can be installed as an app, and works offline once it has loaded.

**Opens:** PDF, Word (.docx), spreadsheets (.xlsx, .csv, .tsv), text and code, HTML and Markdown (with a live preview), images, audio and video, and ZIP archives.

**Privacy:** FilePop never uploads your files and never saves them to browser storage. Unsaved changes are lost when you close a tab, so save a copy first.

## Install

| Device | How |
| --- | --- |
| Windows | Download the `.exe` installer from the Releases page and run it. Windows may warn about an unknown publisher: click *More info*, then *Run anyway*. |
| Linux | Download the `.AppImage` (make it executable and run it) or the `.deb` (`sudo apt install ./FilePop_*.deb`). |
| Android | Download the `.apk` from the Releases page and open it. Allow installs from your browser or file app when asked. |
| iPhone and iPad | Open the web app in Safari, tap Share, then Add to Home Screen. There is no App Store version. |
| Any computer | Open the web app in Chrome or Edge and click **Install FilePop**. |

## Offline

After the first load, FilePop works without internet. On iPhone and iPad, Safari may clear the offline copy if the app is not opened for about a week, so open it while online now and then.

## For developers

- `web/` is the app. `index.html` holds the whole app in one file, including its PDF, Word and spreadsheet engines. `sw.js` is the offline service worker. Netlify publishes this folder (see `netlify.toml`).
- `src-tauri/` is the Windows and Linux app (Tauri 2). Its native Save As is the `save_file` command.
- `android/` builds the Android APK as a Trusted Web Activity, which runs the web app in Chrome. See `android/README.md` for the signing key and the one-time setup.
- `.github/workflows/release.yml` builds every installer when you push a version tag.

### Release

1. Update the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `android/twa-manifest.json` and the version label (`FilePop v3.1`) in `web/index.html`.
2. Tag and push: `git tag v3.1.0 && git push origin v3.1.0`
3. Check the Actions tab, then review the new GitHub Release.
