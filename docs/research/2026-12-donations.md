# Research: an optional tip path for Drop Station

- **Date:** 2026-12-14
- **Status:** Research note. No decision yet; the owner picks one path, then an ADR
  records it.
- **Question:** Drop Station is free, MIT, local-only and ad-free. Can it earn a small
  amount of passive income without breaking any of that?

---

## 1. The constraint that decides everything

The product promise is: photos never leave the PC, no account, no telemetry, no cloud.
That rules out most "monetisation" ideas before the fees even matter:

| Idea | Why it is rejected |
| --- | --- |
| Cloud conversion service | Uploads personal photos to a server. Banned in `CLAUDE.md` §7 and would contradict `docs/06-security.md`. |
| Pro licence that unlocks features | MIT licence already grants everyone the right to use, modify and sell the code. Gating paid features on top of MIT is legal but confusing to users and impossible to enforce. |
| Ads / sponsored installers | Ships a network surface and third-party code into a privacy tool. No. |
| Telemetry-funded | Same reason. |
| Subscription "for support" | Recurring billing for a small one-shot utility annoys more people than it earns. |

What is left: **optional, voluntary tips**, plus **separately scoped paid help** (someone
pays for a person's time, not for the software).

---

## 2. Options checked (fees as published on 2026-12-14)

### GitHub Sponsors

- Personal accounts: **no platform fee**, so 100% reaches the developer.
- Organisation accounts: **up to 6%** (3% card processing + 3% GitHub service).
- Requires enrolment, bank and tax details, 2FA. Availability depends on region.
- Puts a **Sponsor** button on the repository itself, which is the lowest-friction
  placement for a GitHub-hosted project.
- Sources: [About GitHub Sponsors](https://docs.github.com/en/sponsors/getting-started-with-github-sponsors/about-github-sponsors),
  [Fees and taxes](https://docs.github.com/en/sponsors/sponsoring-open-source-contributors/about-sponsorships-fees-and-taxes),
  [Setup for a personal account](https://docs.github.com/en/sponsors/receiving-sponsorships-through-github-sponsors/setting-up-github-sponsors-for-your-personal-account)

### Ko-fi

- **Free mode: 0% platform fee on one-time tips.** A flat **5%** applies to everything
  else (shop items, memberships, monthly tips, commissions).
- Optional Gold plan, **$12/month**, removes the 5% on those.
- Card processing is charged on top by the payment provider, whichever mode is used.
- Also supports memberships — but a membership implies ongoing content, which this
  project does not produce, so only the tip jar is relevant.
- Sources: [Ko-fi pricing](https://ko-fi.com/pricing),
  [Does Ko-fi take a fee?](https://help.ko-fi.com/hc/en-us/articles/360002506494-Does-Ko-fi-take-a-fee)

### Buy Me a Coffee

- **5% platform fee** per transaction, no monthly fee; processing on top.
- Fine product, but a worse rate than Ko-fi Free for exactly the same job.
- Source: [How to calculate charges](https://help.buymeacoffee.com/en/articles/8105744-how-to-calculate-charges-on-your-payment)

### Patreon

- **10% platform fee** for new creators plus processing.
- Built for recurring memberships and gated posts. Wrong shape for a tip jar.
- Source: [A standard platform fee for new creators](https://support.patreon.com/hc/en-us/articles/36426991446797-A-standard-platform-fee-for-new-creators-effective-after-August-4-2025)

### Stripe Payment Links

- No monthly fee; standard Stripe per-transaction pricing; a hosted, branded checkout
  page that accepts a customer-chosen amount.
- No code required — it is just a URL.
- More setup than Ko-fi (account, business details, tax handling is yours), but it is
  the only option that keeps the whole flow on your own domain.
- Sources: [Payment Links](https://docs.stripe.com/payment-links), [Pricing](https://stripe.com/pricing)

### Microsoft Store

- Relevant only if the MSI/NSIS installers are later replaced by a Store submission.
- Current policy (7.20, effective 2026-10-22) distinguishes voluntary donations from
  donations that grant a digital benefit; the latter can require Store in-app purchase.
- A Store listing also means Microsoft certification, a fee, and an update pipeline.
  Out of scope for a v0.1 utility.
- Source: [Microsoft Store Policies 7.20](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies)

---

## 3. Comparison at a glance

| Path | Platform fee on a $5 tip | Setup effort | Where the button lives |
| --- | --- | --- | --- |
| GitHub Sponsors (personal) | 0% (+ processing) | Medium: enrolment, bank, tax, 2FA | Repository Sponsor button |
| Ko-fi Free | 0% (+ processing) | Low: account, payout details | Any page or README link |
| Buy Me a Coffee | 5% (+ processing) | Low | Any page or README link |
| Patreon | 10% (+ processing) | Medium | Any page; built for memberships |
| Stripe Payment Link | Stripe processing only | Medium: account, tax | Any page, own branding |

---

## 4. Recommendation

**Ship nothing in the app. Add one tip destination to the repository and the website.**

1. **Primary: GitHub Sponsors on the owner's personal account.** Zero platform fee,
   and the Sponsor button appears on the repo where the code lives.
2. **Secondary: a Ko-fi page in Free mode**, linked from the owner's existing site
   (<https://oopsielazy.github.io/>) and from `README.md`. Ko-fi gives people who do not
   have a GitHub account a one-click way to leave a tip.
3. **Do not** put payment code, a licence check, an account, or a network call in the
   app. A tip must never be a condition for the app working.

### What this costs to implement

| Change | Effort |
| --- | --- |
| `.github/FUNDING.yml` with the real handle(s) | one small file |
| A "Support development" line in `README.md` | one line |
| A Drop Station section on the portfolio site linking to Releases and the tip page | a page, on the website repo |
| Release notes mention the tip link once | one line |

That is the whole passive-income surface. No server, no database, no secrets.

### Why not an in-app "Support" menu item yet

The native menu lives in `app/src-tauri/src/lib.rs` and is rebuilt from the page's state.
Adding an item that calls the OS browser is small, but it means shipping a hard-coded
external URL in a build, and it is dead weight if the URL changes. Start with the README
and the website; add the menu item only if downloads are high enough that people ask
where to donate.

---

## 5. The "tiny service" idea

Asked about as a possible separate product. The honest version:

- **Do:** paid, one-off help — "I will set this up on your PC and show you how to move
  photos from your phone." Time-boxed, invoiced, unrelated to the app's code.
- **Do not:** a hosted conversion API, a photo-sync service, or anything that stores
  someone else's photos. That is a different product with hosting, breach liability and
  ongoing support, and it contradicts the local-only pitch that makes Drop Station
  worth using.
- Note the licensing reality: MIT already permits commercial use of the code, so a
  "commercial licence" cannot be sold as a requirement. Tips and paid help are clean;
  a licence gate is not.

---

## 6. Open questions for the owner

1. Which destination do you want as the primary — GitHub Sponsors, Ko-fi, or a Stripe
   Payment Link?
2. What is the exact page URL? Nothing is committed until a real URL exists; a
   placeholder would be a broken button.
3. Is the `nottco` name yours? Searches resolve `nottco.com` to Nott Company, an
   unrelated hydraulics firm. `nottco.local` is only the app's LAN address and does not
   imply ownership of that domain.

---

## 7. What was deliberately not done

- No `FUNDING.yml` was added with a guessed handle: an unenrolled account shows a broken
  Sponsor button.
- No in-app donation link: needs the final URL and an ADR.
- No pricing page, no tiers, no membership benefits: there is no ongoing content to sell.
