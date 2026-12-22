# ST-224 - A result I asked for tells me it is ready

Full cycle (new stored record, contract rows), size M. Green light of the pilot on 2026-12-22 to prepare and execute; the contract rows are signed before the merge.

## Need
On 22 December the local narration results were ready for an hour before the pilot knew, and he had asked for them. A finished task whose result waits without his knowledge is a product failure (`docs/product-direction.md` §2, reference case).

As the pilot, when a result I asked for becomes usable, I see it in Anvil at once: what it says, where it is, and any decision expected. It is still there when I come back, once, until I close it.

## Acceptance
- **AC-1** Only a result recorded as asked for is announced; the entry says who recorded the request (you, a session, or an unverified local command). Any other finished work stays in Work.
- **AC-2** The announcement holds the essential result (three lines at most), where it is, and the decision expected if there is one. A pull request opens in Review; a work item opens Work; a file is a path to copy.
- **AC-3** It is kept while I am away: closing the page, restarting the service or the machine loses nothing.
- **AC-4** The same result announced twice shows once; a corrected result replaces the first one and is announced again, even after I closed it.
- **AC-5** A result ready is never mixed with an intervention required: two lists, two counts, two words (ST-226 natures).
- **AC-6** Results of two projects with the same key never meet.
- **AC-7** No model call, nothing outside the application (no push, no mail, no system notification).

## Out of scope
Rules per kind of event, quiet hours, grouping, system notifications, detecting that an awaited result will never come: it stays under "Still awaited" with its age. The role cards of the sessions Anvil starts (conditions of the signature, `docs/contract/ST-224.md`).
