# ST-87 plan amendments after the devil's-advocate review (accepted as given)

- T-1 dropped: no new `client` field, no server change, no `docs/contract/ST-87.md`, no Rust. AC-5 and Q-2 fall with it. The Google client-file hint (path, mode 0600, FULL client_id) is static text on the "Google connected" row.
- Light cycle kept (now UI only, zone Gen).
- An unknown state (read failed or not offered) never shows as done and keeps the card visible.
- A Hide button on the card, stored in `localStorage` (`arbitre.getStarted.hidden`).
- An environment is "used" when it has a GitHub login, a connected Google account or a capacity above 0; per-environment rows only count used environments, so an unused one never blocks hiding the card. (`plan.capacity.show` returns a default when unset, so "set" means above 0.)
- AC-4 as built: the Today sync note sits next to "Sync to calendar" (`CalendarSync.tsx`); the Touch ID window closes-on-reload sentence sits in the card footer, together with the `serve install` hint (Q-1). `presence.ts` and `Today.tsx` untouched.
