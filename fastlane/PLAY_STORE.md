# Publishing on Google Play

Steps to put Dual N-Back on Google Play, with the answer to give in each
Play Console form. Package name: `dev.nutsandbolts.nback`.

## 1. Developer account

- **Personal account** ($25, identity verification). Accounts created after
  November 2023 must run a **closed test with at least 12 testers opted in
  for 14 consecutive days** before they can apply for production access
  (step 8). Invite 15–20 people: anyone who opts out before day 14 doesn't
  count.
- Public developer name: "Nuts and Bolts".
- Developer contact email (shown on the listing): hello@nutsandbolts.dev.
  Play also asks for a phone number and verifies identity.
- **Trader status (EU Digital Services Act):** Play asks whether you are a
  trader. As a registered business, declare yes; the business name,
  address, phone number and email are then shown on the listing in the EU.
- An organization account (with a D-U-N-S number) would skip the closed
  test; apps can be transferred to one later.

## 2. Payments profile

A personal developer account uses an **individual** payments profile, in
your legal name. For a sole proprietorship that's the business itself (same
person, same tax number), so nothing else is needed. If the profile's
settings have a tax information or VAT field, add the VAT number there. The
invoices you issue to Google carry Google's VAT number and yours, under the
reverse charge, whatever the profile type. Needed even for a free app if
you may ever sell anything.

**Price: free.** An app published as free can never be changed to paid on
Google Play. This is intended: the game launches free.

## 3. App signing and the App Bundle

Play only accepts App Bundles (`.aab`).

- Turn on **Play App Signing** (the default for new apps). Google keeps the
  app signing key; our existing release keystore becomes the **upload key**.
  Choose "Use Google-generated key" for app signing, and upload bundles
  signed with our keystore.
- Keep the keystore and its passwords backed up. If the upload key is lost,
  it can be reset through Play support, but not without a delay.
- Build the bundle:
  - locally: `just android-release` with `ANDROID_KEYSTORE_PATH`,
    `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and
    `ANDROID_KEY_PASSWORD` set, which writes `target/nback-release.aab`
    (and the APK);
  - or from CI: push a `vX.Y.Z` tag; the release workflow attaches
    `nback-android-vX.Y.Z.aab` to the GitHub release.
- The versionCode comes from the tag: `major*10000 + minor*100 + patch`
  (1.1.0, the first Play release, is 10100; v1.0.0 was released before
  the Play listing existed). Every upload needs a higher versionCode, so tag a new
  version for each upload. A local build without the Gradle properties
  `versionCode`/`versionName` gets versionCode 1.
- Already met: target API 36, 64-bit (arm64-v8a) native code, 16 KB page
  alignment.

## 4. Create the app

Play Console > Create app:

| Field | Answer |
| --- | --- |
| App name | Dual N-Back: Memory Trainer |
| Default language | English (United States) |
| App or game | Game |
| Free or paid | Free |

## 5. App content (Policy > App content)

| Form | Answer |
| --- | --- |
| Privacy policy | https://manuelmauro.github.io/nback/privacy.html |
| App access | All functionality is available without special access (no login). |
| Ads | No, the app does not contain ads. |
| Content rating | Fill in the IARC questionnaire: category Game (puzzle); no violence, sexual content, language, controlled substances, gambling or user interaction; no data shared; no purchases. Expected: Everyone / PEGI 3. |
| Target audience and content | Ages 13 and over (13–15, 16–17, 18+). Not directed at children, so the Families policy does not apply. "Appeals to children": no. |
| News app | No. |
| Data safety | Collects data: **No**. Shares data: **No**. (Settings and history stay on the device; the app has no INTERNET permission, no SDKs, no accounts.) Data deletion: not applicable, nothing is collected; the policy explains how to delete local data. |
| Government app | No. |
| Financial features | None. |
| Health | None. Do not declare health features: the app makes no medical claims. |

## 6. Store settings

| Field | Answer |
| --- | --- |
| App category | Game > Puzzle (Brain Games, if offered, also fits) |
| Tags | Puzzle, brain games, memory (pick from Play's list) |
| Email | hello@nutsandbolts.dev |
| Website | https://github.com/manuelmauro/nback |
| Phone | optional, leave empty |

## 7. Main store listing

All assets are in `fastlane/metadata/android/en-US/` (the fastlane `supply`
layout, also read by F-Droid):

| Listing field | File | Limit |
| --- | --- | --- |
| App name | `title.txt` | 30 chars |
| Short description | `short_description.txt` | 80 chars |
| Full description | `full_description.txt` | 4000 chars |
| App icon | `images/icon.png` | 512×512 PNG |
| Feature graphic | `images/featureGraphic.png` | 1024×500 PNG, no alpha |
| Phone screenshots | `images/phoneScreenshots/1.jpg`…`6.jpg` | 1080×2160 |
| Release notes (1.1.0) | `changelogs/10100.txt` | 500 chars |

- The feature graphic is drawn by `fastlane/tools/feature_graphic.swift`
  (see the comment at its top for how to run it).
- Keep the listing free of medical or "raises IQ" claims; describe it as a
  working-memory game.
- Tablet screenshots are optional; the phone set is enough to publish.

## 8. Release

1. Testing > Internal testing: upload the first `.aab` to check that the
   bundle is accepted and installs from Play.
2. Testing > Closed testing: add the testers (an email list or a Google
   Group), share the opt-in link, keep at least 12 opted in for 14
   consecutive days, then apply for production access from the Dashboard.
3. Production: create a release with the same bundle (or a newer tag), paste
   `changelogs/<versionCode>.txt` as the release notes, choose the countries,
   and send it for review.
