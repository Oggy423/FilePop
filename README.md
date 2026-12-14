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
- `src-tauri/` is the Tauri 2 project for every app. It bundles the `web/` folder inside each app, so the apps never open the website.
  - Windows and Linux: native Save As and Open dialogs (`save_file`, `pick_files`).
  - Android: the Storage Access Framework picks and saves files (`src-tauri/src/lib.rs`).
  - iPhone and iPad: `src-tauri/gen/apple` is created by `tauri ios init` in CI. `src-tauri/Info.ios.plist` lists the file types the app opens.
- `.github/workflows/release.yml` builds every app when you push a version tag and attaches the files to the GitHub Release.
  - The Android APK is signed with the `ANDROID_*` secrets. Without them it is a test APK with a throwaway key.
  - The iPhone app is built only when the `APPLE_*` secrets are set, and it needs a paid Apple Developer account.

### Release

1. Update the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and the version label (`FilePop v3.1`) in `web/index.html`. Raise `bundle.android.versionCode` in `src-tauri/tauri.conf.json` for each Android release, because Android only installs an update with a higher number.
2. Tag and push: `git tag v3.1.0 && git push origin v3.1.0`
3. Check the Actions tab, then review the new GitHub Release.

### Release secrets

Set these in the repository's Actions secrets. None of them is stored in git.

- `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`: sign the release APK. Without them the Android job builds a debug-signed `FilePop-<version>-test.apk` for testing only.
- `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_PROVISIONING_PROFILE`, `APPLE_TEAM_ID`: sign the iPhone and iPad app. These need an Apple Developer account. Without them the iOS job does nothing and uploads nothing.
