# Google Calendar: one-time setup

OpenArbitre reads your Google Calendar through an OAuth client **you** create in your own Google Cloud project. Nothing is shared with the project's authors, and no credential lives in this repository. The steps below are done once per Google account. Sources are the official Google pages linked in each step; the console wording was checked against them on 2026-12-07 and can drift, so trust the page if the screen differs.

> Status: the Google Cloud steps (1 to 5) work today. Step 6 (`arbitre calendar connect`) exists since ST-10 PR 2 (`.ctdd/stories/ST-10/`); it has not yet been run against a real Google account (PR 3).

## What you need

- A Google account, and for a Workspace account, the rights to create a project (a Workspace admin has them).
- A browser on the machine where `arbitre` runs. The consent screen opens in it and sends the answer back to a local port.

## 1. Create or pick a Google Cloud project

[Create a Google Cloud project](https://developers.google.com/workspace/guides/create-project): in the Google Cloud console, Menu, **IAM & Admin**, **Create a Project**. Give it a **Project Name** (for example `openarbitre`), pick the **Location** (your Workspace organization), **Create**. Select the project in the project picker afterwards. An existing project is fine.

## 2. Enable the Google Calendar API

[Enable Google Workspace APIs](https://developers.google.com/workspace/guides/enable-apis): Menu, **APIs & Services**, **Library**, search for **Google Calendar API**, **Enable**. Command-line equivalent: `gcloud services enable calendar-json.googleapis.com`.

## 3. Configure the consent screen (Google Auth platform)

[Configure OAuth consent](https://developers.google.com/workspace/guides/configure-oauth-consent): Menu, **Google Auth platform**, then:

1. **Branding**: **App name** `OpenArbitre`, **User support email** your own address, contact email, accept the policy checkbox, **Create**.
2. **Audience**: choose the user type.
   - **Internal** (Workspace only): only accounts of your organization can consent, and no review is needed. **Choose this if you can.**
   - **External**: add your address under **Test users**. While the publishing status is **Testing**, Google issues refresh tokens that **expire after 7 days** ([OAuth 2.0 overview, "Refresh token expiration"](https://developers.google.com/identity/protocols/oauth2)): `arbitre` would ask you to connect again every week. A personal `@gmail.com` account can only use External.
3. **Data Access**: **Add or Remove Scopes**, add `https://www.googleapis.com/auth/calendar.events` (description: "View and edit events on all your calendars", [Calendar scopes](https://developers.google.com/workspace/calendar/api/auth)), **Save**. Write access is needed to put focus blocks in your calendar.

The Google pages word the 7-day rule for External apps only and do not say outright that Internal is exempt. If tokens still expire on an Internal app, tell us: it is a recorded risk (`.ctdd/stories/ST-10/arbitrations.md`, A-2).

## 4. Create the OAuth client (Desktop app)

[Create access credentials](https://developers.google.com/workspace/guides/create-credentials): Menu, **Google Auth platform**, **Clients**, **Create Client**, **Application type**: **Desktop app**, **Name** `arbitre`, **Create**. The console shows the **Client ID** and a **Client secret**.

## 5. Where the values go

- **Client ID**: not a secret. You pass it once to `arbitre calendar connect`. Do not commit it either: it identifies your project.
- **Client secret**: Google's own page says "Desktop apps are public clients and cannot keep secrets confidential" ([OAuth 2.0 for desktop apps](https://developers.google.com/identity/protocols/oauth2/native-app)). It is therefore not a secret in the cryptographic sense, but treat it as private anyway: never commit it, never paste it into an issue. `arbitre` stores it with your token in the system keychain, and only ever reads it from standard input (so it does not appear in your shell history or the process list).
- The same page lists the secret as optional in the token exchange. In practice the Desktop client type may still demand it; pass it if the console shows one.

## 6. First consent

```
printf '%s\n' "<client secret>" | arbitre calendar connect --client-id "<client id>" --secret-stdin
```

`arbitre` opens your browser on Google's consent page, you pick the account and accept the read-only scope, Google redirects to `http://127.0.0.1:<random port>` (a short-lived listener of `arbitre`), and `arbitre` stores the refresh token in the login keychain (item `openarbitre.calendar`, account `google:<account id>`). Then:

```
arbitre calendar status      # connected account, scope, last read, counts per event kind (no titles)
arbitre plan day             # the day's capacity now follows the calendar
```

`arbitre calendar disconnect` revokes the token at Google and deletes the keychain item; if Google cannot be reached it still deletes the local credential and says the token was not revoked. Off macOS the credential is a mode 0600 file under `$XDG_CONFIG_HOME/openarbitre/` (readable by any process of your user).

macOS may show one keychain dialog the first time. Click **Always Allow** only if it names `arbitre`; any other name means something else is reaching for the secret: refuse it.

## Keep the keychain from asking again after a rebuild (macOS)

The keychain item names the binary that created it by its code identity. A binary built by `cargo build` is signed ad hoc, and an ad-hoc signature "identifies exactly one instance of code" (`man codesign`): after a rebuild or an upgrade, macOS asks again. To keep one identity across builds, sign `arbitre` yourself with a stable code signing identity. This is your gesture: `arbitre` never signs itself.

1. List the identities you can sign with: `security find-identity -v -p codesigning`. Use one of those names (an Apple Developer certificate, or a code signing certificate you created in your own keychain; creating one is Apple's procedure, not covered here).
2. Sign, replacing the existing signature: `codesign -f -s "<identity>" target/release/arbitre` (`-f` replaces a signature, `-s` names the identity; `man codesign`). Repeat after every build, then run `connect` again once if the keychain item was created by an earlier identity.
3. Check: `codesign -dv target/release/arbitre` must show `Authority=` lines and no `Signature=adhoc`, and `codesign -d -r- target/release/arbitre` must print a `designated =>` requirement that names your certificate, not `cdhash H"..."` (an ad-hoc binary prints the `cdhash` form).

`arbitre` offers no command that prints a calendar secret: the keychain item is used inside `arbitre calendar` and the planner only. A prompt that names another program is something else reaching for it: refuse it.

## Reconnecting

Run `connect` again when `arbitre` reports `agenda_credentials`: the token was revoked, expired (7 days for an External app in Testing, 6 months unused, 100 tokens per account and client), or an admin restricted the app. When write blocks arrive (ST-15b), the scope widens to `calendar.events` and you consent once more: Google does not support incremental authorization for desktop apps ([same page](https://developers.google.com/identity/protocols/oauth2/native-app)).
