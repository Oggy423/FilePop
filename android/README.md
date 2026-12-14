# Android APK (Trusted Web Activity)

The Android app is a Trusted Web Activity: the APK opens the hosted FilePop web app in Chrome, full screen, with no WebView. CI builds it with Bubblewrap 1.28.1 from `twa-manifest.json` in this folder. The workflow is `.github/workflows/release.yml`.

iOS is not part of this build.

## 1. Fill in the Netlify host (before the first release)

In `twa-manifest.json`, replace every `REPLACE_WITH_NETLIFY_HOST` with the site host, without `https://`, for example `your-site.netlify.app`. A single search and replace covers all four places (`host`, `webManifestUrl`, `iconUrl`, `maskableIconUrl`).

The site must be live when CI runs. Bubblewrap downloads the icons and the web manifest while it generates the Android project. The workflow stops early if the placeholder is still there.

## 2. Create the signing key (one time)

Run this on a machine with JDK 17 (`keytool` ships with the JDK):

```
keytool -genkeypair -v \
  -keystore android.keystore \
  -alias filepop \
  -keyalg RSA \
  -keysize 2048 \
  -validity 10000
```

keytool asks for a keystore password, a key password (press Enter to reuse the keystore password) and your name fields. Back up `android.keystore` and both passwords somewhere outside this repository. If you lose them, Android will not accept updates signed with a new key, so the app cannot be updated for existing users. Never commit the keystore (`.gitignore` blocks `*.keystore`).

## 3. Add the GitHub secrets

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | The keystore as one line of base64. Linux: `base64 -w 0 android.keystore`. macOS: `base64 -i android.keystore \| tr -d '\n'` |
| `ANDROID_KEYSTORE_PASSWORD` | The keystore password |
| `ANDROID_KEY_ALIAS` | `filepop` (the alias used above) |
| `ANDROID_KEY_PASSWORD` | The key password (the same as the keystore password if you pressed Enter) |

## 4. Digital Asset Links (full screen, no address bar)

Get the certificate fingerprint:

```
keytool -list -v -keystore android.keystore -alias filepop
```

Copy the value after `SHA256:` (it is colon-separated) into `assetlinks.template.json`, replacing `REPLACE_WITH_SHA256_FINGERPRINT`. Then copy the completed file to `web/.well-known/assetlinks.json` and deploy. It must be reachable at `https://<host>/.well-known/assetlinks.json`.

Without this file the APK still runs, but Chrome shows its address bar.

## 5. Release

1. Bump the version in three places: `"version"` in `src-tauri/tauri.conf.json`, `version` in `src-tauri/Cargo.toml`, and `"appVersion"` in `twa-manifest.json`.
2. Increase `"appVersionCode"` in `twa-manifest.json` by at least 1. Android requires it to go up on every release. CI does not check it.
3. Push a tag such as `v3.1.0`, or run the workflow by hand and type the tag. The workflow stops if the three version fields do not match the tag.

The release gets the Windows `.exe`, the Linux `.AppImage` and `.deb`, and `FilePop-v<version>.apk`.

## Why the Bubblewrap commands look like this

- `bubblewrap update --skipVersionUpgrade` generates the Android project without changing the version. `bubblewrap build` on its own would add 1 to `appVersionCode` and rewrite `twa-manifest.json` whenever `manifest-checksum.txt` is missing, which is always the case on a fresh checkout.
- `--skipPwaValidation` is not used. In Bubblewrap 1.28.1 `build` never runs PWA validation, so the flag has no effect.
- The signing passwords come from `BUBBLEWRAP_KEYSTORE_PASSWORD` and `BUBBLEWRAP_KEY_PASSWORD`, which the workflow sets from the secrets, so Bubblewrap never prompts.
- The keystore is decoded to `$RUNNER_TEMP` at run time and passed with `--signingKeyPath`. It is deleted at the end of the job.
