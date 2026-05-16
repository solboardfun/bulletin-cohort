# SOLBOARD — Deployment Guide

End-to-end walkthrough from this folder to a live public URL with shared backend and real Solana wallets. ~25 minutes start to finish.

Final state:
- Free Supabase project storing tiles + images
- GitHub repo holding code
- Public Vercel URL (e.g. `solboard.vercel.app`) anyone can visit
- Phantom / Solflare / Backpack wallets can connect in Live mode

Five phases:
1. Set up Supabase
2. Paste keys into `index.html`
3. Push to GitHub
4. Deploy on Vercel
5. (Optional, later) Deploy the Anchor program

---

## Phase 1 — Supabase (8 min)

> **Already running TONboard on Supabase?** Don't reuse its project. Create a brand-new project for SOLBOARD (free tier covers multiple projects per account). Sharing one project would mix tiles between the two boards.

1. [supabase.com/dashboard](https://supabase.com/dashboard) → **New project**
2. Name: `solboard` · Password: click **Generate**, save it · Region: closest to you
3. Click **Create new project** → wait ~2 min for the green "Healthy" status
4. Left sidebar → **SQL Editor** → **+ New query**
5. Open `supabase-setup.sql`, copy the whole file, paste, click **Run**. Expect "Success. No rows returned."
6. Left sidebar → ⚙️ **Project Settings** → **API Keys**. Copy two things into a notepad:
   - **Project URL** — looks like `https://abcxyz.supabase.co`
   - **anon public key** — long string starting with `eyJ…`

> ⚠️ The Project URL must NOT end with `/rest/v1/`. The Supabase JS client appends that itself. If you copy from the "Data API → Overview" page, you'll see the wrong URL — go to **Project Settings → API** instead.

✅ Checkpoint: URL + key saved.

---

## Phase 2 — Paste keys into index.html (2 min)

1. Open `index.html` in any text editor (VS Code / Sublime / Notepad — NOT a browser)
2. Cmd/Ctrl+F → search `SUPABASE_URL`. You'll see:
   ```js
   const SUPABASE_URL      = '';
   const SUPABASE_ANON_KEY = '';
   ```
3. Paste between the quotes:
   ```js
   const SUPABASE_URL      = 'https://abcxyz.supabase.co';
   const SUPABASE_ANON_KEY = 'eyJhbGci…';
   ```
4. Save. Double-click `index.html` to open it in your browser.

✅ Checkpoint A — board sync: Sync badge in the top-left says **SHARED · LIVE** (teal). Open the page in a second tab → claim a tile in tab 1 → it appears in tab 2 within ~1 second.

✅ Checkpoint B — chat: in tab 1, click **Connect Wallet** (top right) → you get a mock account with 10 SOL. The left chat panel unlocks. Type a message and hit Enter. It should appear instantly in tab 1, and in tab 2 within ~1 second.

If chat doesn't appear in either tab:
- "relation public.chat_messages does not exist" → you ran an older version of `supabase-setup.sql`. Re-paste the latest one — it adds the chat table without touching the tiles table.
- Chat works in your tab but not the other → realtime not on for `chat_messages`. In Supabase → **Database → Replication** add `chat_messages` to the `supabase_realtime` publication, OR just re-run the SQL (it does this for you).

If you see `LOCAL · OFFLINE`: press F12 → Console → look at the red error.
- "fetch failed" / 404 → URL is wrong (probably has `/rest/v1/` on the end — drop it)
- "JWT expired" / "Invalid API key" → re-copy the anon key
- "relation public.tiles does not exist" → re-run `supabase-setup.sql`

---

## Phase 3 — Push to GitHub (5 min)

1. [github.com](https://github.com) → top-right **+** → **New repository**
2. Name: `solboard` · **Public** · do NOT tick "Add a README"
3. **Create repository**
4. On the empty repo page, click **"uploading an existing file"** in the middle
5. Drag **only these files** (not `program/` — that's deployed separately):
   - `index.html` (the edited version with your keys)
   - `supabase-setup.sql`
   - `README.md`
   - `DEPLOY.md`
6. Commit message: `Initial commit` → **Commit changes**

✅ Checkpoint: The repo page lists those files.

> The `program/` folder (Rust code) lives in a separate Anchor workspace, not in the frontend repo. Keep them separate — frontend deploys to Vercel, program deploys to Solana.

---

## Phase 4 — Deploy on Vercel (5 min)

1. [vercel.com](https://vercel.com) → **Sign Up** → **Continue with GitHub** → authorize
2. Dashboard: **Add New…** → **Project**
3. Find `solboard` → click **Import**
4. Configuration screen — **leave everything default**:
   - Framework Preset: Other
   - Build / Output / Install commands: all empty
5. Click **Deploy** → wait ~30 sec
6. **Continue to Dashboard**. Public URL at the top: `https://solboard-yourname.vercel.app`. Click it.

✅ Checkpoint: visiting that URL on any device shows the app with `SHARED · LIVE` badge. Tiles claimed on phone appear on laptop in realtime.

### Custom domain (optional)

In your Vercel project → **Settings → Domains** → type your domain → Add. Vercel shows DNS records to copy to your registrar.

---

## Phase 5 — Going on-chain (deferred, optional)

Skip this until you actually want SOL on the line. The demo is fully usable without it.

When ready:

### 5.1 Install Anchor

Follow [anchor-lang.com/docs/installation](https://www.anchor-lang.com/docs/installation). You'll need:
- Rust
- Solana CLI
- Anchor CLI
- Node.js

### 5.2 Deploy the program

```bash
anchor init solboard
cd solboard
# replace programs/solboard/src/lib.rs with program/lib.rs from this folder
anchor build
anchor keys list                          # shows your program ID
# paste that ID into declare_id!() in lib.rs and into Anchor.toml
anchor build                              # rebuild with the right ID
solana config set --url devnet
solana airdrop 2                          # if needed
anchor deploy
```

Save the program ID. Mint a treasury keypair: `solana-keygen new -o treasury.json` and note its pubkey.

### 5.3 Initialize the board

Write a small init script under `tests/` and run:

```ts
await program.methods
  .initialize(new BN(10_000_000))   // 0.01 SOL per tile
  .accounts({ treasury: new PublicKey('YOUR_TREASURY_PUBKEY') })
  .rpc();
```

### 5.4 Wire the frontend

In `index.html`, replace:

```js
const PROGRAM_ID = 'YourProgramID...';
const TREASURY   = 'YourTreasuryPubkey...';
const SOLANA_RPC = 'https://api.mainnet-beta.solana.com';  // swap for Helius/QuickNode in prod
```

Then build out the actual `program.methods.claimTile(...).rpc()` call where the current stub says "deploy the Anchor program first" — see README.md "Implement on-chain claim flow" for the sketch.

Commit, push, Vercel redeploys in 30 sec.

### 5.5 Test on devnet first

```bash
anchor deploy --provider.cluster devnet
```

Switch your wallet (Phantom etc.) to devnet, drop in your devnet program ID + treasury, claim a tile. Once you trust it, repeat on mainnet-beta.

---

## Updating later

Any change:

**Web UI** → click the file in your GitHub repo → ✏️ pencil → edit → Commit. Vercel auto-redeploys in 30 seconds.

**Git CLI**:
```bash
git add . && git commit -m "describe change" && git push
```

---

## Common issues

**Sync badge stuck on `LOCAL · OFFLINE`** — open F12 console.
- "Failed to fetch" + URL ending in `/rest/v1/` → drop the suffix.
- "Invalid API key" → re-copy the anon key from Project Settings → API Keys.
- "relation does not exist" → re-run `supabase-setup.sql`.

**"Image upload failed: new row violates row-level security policy"** — Storage policies didn't apply. Re-run the SQL. Or check **Storage → tiles bucket → Policies** in Supabase dashboard.

**Realtime not firing** — In Supabase → **Database → Replication**, confirm `tiles` is in the `supabase_realtime` publication.

**Wallet picker shows wallets as "Install"** — that wallet isn't installed in this browser. Install it from the linked page, refresh, and reopen the picker. Phantom is the broadest pick — Chrome/Brave/Edge/Firefox/iOS/Android extension.

**Vercel asks for an Output Directory** — Settings → General → Build & Development. Set Output Directory to `.` (a single dot). Redeploy.

**Mainnet transaction fails with "Insufficient funds for rent"** — Solana charges a tiny rent for new accounts. Make sure the payer wallet has ~0.05 SOL beyond the tile price.

**"Transaction simulation failed: This program may not be used for executing instructions"** — your `declare_id!()` doesn't match the deployed program. Run `anchor keys sync` and redeploy.

---

## Tightening security for production

The default `supabase-setup.sql` is intentionally permissive — fine for a public demo, not for a real product. Before treating this as production:

1. **Auth** — Supabase Auth (Magic Link, OAuth) + change RLS to require `auth.uid() = owner` for update/delete.
2. **Rate limits** — Edge Function in front of inserts, or a per-IP throttle.
3. **Moderation** — `approved boolean default false` column; only display approved tiles to non-owners.
4. **Storage policies** — require `auth.role() = 'authenticated'` for uploads.

On the on-chain side, the program already enforces owner-only update/transfer. What you still need to deal with: spam claims (raise the price, add a cooldown), and offensive content (no chain-level fix — handle in the frontend by maintaining an off-chain blocklist).

---

Hit me with the specific error if anything trips up. Phase + exact text → quick to debug.
