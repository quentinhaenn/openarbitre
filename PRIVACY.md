# Privacy

OpenArbitre is a local tool. It runs on your machine and collects nothing.

- **No data leaves your machine for the project's authors.** There is no telemetry, no analytics, no account and no server run by the project.
- **Google Calendar.** When you connect a Google account, OpenArbitre reads your calendar events and, when you apply your planned blocks, writes them (scope `calendar.events`) through an OAuth client that you create in your own Google Cloud project. Events are read and written by your machine only. The token stays in your system keychain. Nothing is sent to the project's authors.
- **Other services you connect** (GitHub through the `gh` CLI, AI providers you configure) are called directly from your machine, with your own credentials, under those services' own terms.
- **Your data** (store, memory, plans) lives in your local data directory. You can delete it at any time; `arbitre calendar disconnect` revokes the Google token and deletes it from the keychain.

Questions: open an issue on <https://github.com/quentinhaenn/openarbitre/issues>.
