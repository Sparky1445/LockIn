# SafeIT — Wire Contract

**Version:** 0.1 · **Status:** draft (frozen pending confirmation of `PROPOSED` items and ADRs 0014–0016) · **Author:** Avinash Kumar (M1)
**Scope:** Single source of truth for all HTTP/JSON traffic between the Rust clients (`Encrypter`, `Decipher`) and the Java Policy Server (`Javalin 7 + SQLite`).

> **Authority & provenance note.** Endpoint flows and intent derive from `Docs/PROTOCOL_FLOWS.md` (Fidelity D — reconstructed, not citable for exact field names or paths). Cryptographic inputs, field sizes, and constants are verified against `Docs/SPEC.md` v0.2 (Fidelity A), `Docs/CLAUDE.md` v0.2 (Fidelity B), and `Docs/RECOVERY_NOTES.md` (Fidelity C). Every field, header, or path that cannot be verified directly against `SPEC.md` is marked **`PROPOSED`** and must be confirmed with **Atharwa** before M5 server implementation begins.

---

## 1. Global Wire Rules (Read Once, Enforce Everywhere)

Every endpoint in Section 3 obeys these five rules without exception.

### 1.1 Transport & Content Type
- **Transport:** HTTPS (TLS 1.3 preferred) with certificate pinning on the Rust client.
- **Request / Response body format:** `application/json; charset=utf-8`.
  *(Note: Internal `.sfit` sections — `PUBLIC_HEADER`, `KEY_SLOTS`, `SEALED_POLICY` — remain CBOR per `SPEC.md`. HTTP payloads crossing between the Rust clients and Java Policy Server are JSON as frozen here.)*

### 1.2 JSON Field Casing (`snake_case`)
- **Rule:** Every JSON key on the wire MUST be **`snake_case`** (matching `SPEC.md` and Rust `serde` defaults).
- **Why:** Java naturally names fields `camelCase` (`epochFrom`) while Rust names them `snake_case` (`epoch_from`). A mismatch causes Jackson/Serde to treat the field as absent or fall back to a silent `0` epoch, deriving the wrong KEK and masquerading as a cryptographic failure.
- **Rust enforcement:** Use standard `snake_case` struct fields (or `#[serde(rename_all = "snake_case")]`) and `#[serde(deny_unknown_fields)]` on request DTOs where appropriate.
- **Java enforcement (mandatory):** Annotate **every** DTO field explicitly with Jackson's `@JsonProperty("<snake_case_name>")`, even when configuring `ObjectMapper` with `PropertyNamingStrategies.SNAKE_CASE`:
  ```java
  public final class LicenceRequest {
      @JsonProperty("cid")        public String cid;
      @JsonProperty("device_id")  public String deviceId;
      @JsonProperty("epoch_from") public long epochFrom;
      @JsonProperty("epoch_to")   public long epochTo;
  }
  ```

### 1.3 Base64 Encoding (Binary Blobs on JSON)
- **Rule:** All byte-array fields transported inside JSON MUST use **Base64url without padding** (`RFC 4648 §5`, alphabet `A–Z`, `a–z`, `0–9`, `-`, `_`, no `=`).
- **Why:** Standard Base64 uses `+`, `/`, and `=`, which require percent-encoding in URLs and break intermittently only on inputs whose binary bytes happen to map to indices 62 or 63.
- **Rust:** `base64::engine::general_purpose::URL_SAFE_NO_PAD`
- **Java:**
  ```java
  private static final Base64.Encoder B64_ENC = Base64.getUrlEncoder().withoutPadding();
  private static final Base64.Decoder B64_DEC = Base64.getUrlDecoder();
  ```
  Reject any incoming Base64 string containing `+`, `/`, `=`, or whitespace (fail closed → `403`).

### 1.4 Byte Order (Little-Endian Everywhere)
- **Rule:** All multi-byte integers hashed, signed, or fed into HKDF/AEAD transcripts or AADs MUST be **little-endian**, matching `SPEC.md` (`LE16`, `LE32`, `LE64`).
- **Java `ByteBuffer` gotcha (mandatory fix):** `ByteBuffer.allocate(n)` and `ByteBuffer.wrap(bytes)` in Java default to **`ByteOrder.BIG_ENDIAN`**. Every buffer used for `LE64(e)` in `share_licence_{r,e}` derivation (`"safeit/v1/epoch" || cid || device_id_r || LE64(e)`), `KEK_{r,e}` derivation, or `slot_aad` MUST set little-endian immediately after allocation:
  ```java
  ByteBuffer buf = ByteBuffer.allocate(8);
  buf.order(ByteOrder.LITTLE_ENDIAN);
  buf.putLong(epoch);
  ```

### 1.5 Timestamps & Epoch Arithmetic
- **Rule:** All timestamps on the wire are **UTC Unix seconds as 64-bit integers (`u64` / `i64` JSON integers)**. Never ISO-8601 strings, never milliseconds.
- **Epoch schedule (`SPEC.md` §5.2):**
  ```text
  EPOCH_COUNT = 32
  MIN_EPOCH_LEN = 3600
  window    = not_after - not_before
  epoch_len = max(3600, ceil(window / 32))
  e(t)      = floor((t - not_before) / epoch_len)    // 0 <= e <= 31
  ```
  *(Note: Exact boundary handling when `t == not_after` is pending **ADR 0015** — see Section 4.)*

---

## 2. Mandatory Failure Contract (`CLAUDE.md` Invariant 5)

```text
HTTP/1.1 403 Forbidden
Content-Type: application/json; charset=utf-8

{ "err": "denied", "ref": "0f3a91c4" }
```

**THIS SHAPE IS IDENTICAL FOR EVERY FAILURE ON ALL SEVEN ENDPOINTS.**

- **HTTP status:** Always `403`. Never `400`, `401`, `404`, `422`, or cause-specific `500`s. Distinguishing "unknown container" (`404`) from "revoked recipient" (`403`) or "malformed field" (`400`) creates a decryption/existence oracle.
- **`err` (string):** Constant `"denied"`. Never varies.
- **`ref` (string, `PROPOSED` format: 8 lowercase hex characters):** Generated per request from a cryptographically secure PRNG (`java.security.SecureRandom`). It MUST **NOT** be derived from `cid`, `device_id`, `subject`, or any client-supplied input.
- **Logging:** The internal cause (`BadSignature`, `NoSlot`, `PolicyExpired`, `Revoked`, `Corrupt`, `UnenrolledDevice`, `MalformedRequest`) is written **only to the server log** alongside `ref`.
- **Timing invariance:** Comparison of HMACs, signatures, and tokens MUST use constant-time equality (`MessageDigest.isEqual` in Java; `subtle::ConstantTimeEq` in Rust). Where possible, take a constant-work path (derive-then-discard) so refusal latency does not distinguish `Revoked` from `PolicyExpired` or `UnknownContainer`.

---

## 3. Authentication & Device Challenge (`PROPOSED`)

`PROTOCOL_FLOWS.md` §3 specifies device-key challenge authentication (`⟨challenge⟩ᵈᵉᵛ`) on endpoints 2–5 and an issuer operator credential on endpoints 6–7, without specifying HTTP header names or signature payload formats (`SPEC.md` does not cover HTTP headers). The following headers are **`PROPOSED`** for Atharwa's confirmation:

1. **Device-authenticated endpoints** (`GET /v1/recipients/{id}/devices`, `POST /v1/containers`, `POST /v1/containers/{cid}/sign`, `POST /v1/licence`):
   - `X-SafeIT-Device-Id`: Base64url(32-byte `device_id`), `PROPOSED`
   - `X-SafeIT-Timestamp`: UTC Unix seconds integer string (`±60 s` replay window), `PROPOSED`
   - `X-SafeIT-Nonce`: Base64url(16-byte client/server random nonce), `PROPOSED`
   - `X-SafeIT-Signature`: Base64url(64-byte signature over `"safeit/v1/http-auth" || method || path || timestamp_le64 || nonce || sha256(raw_body)`), `PROPOSED`
   *(Note: Confirm with Atharwa whether `device_pk` is Ed25519 for auth signing + X25519 for HPKE sealing, or X25519-only with XEdDSA, since `SPEC.md` §4 lists HPKE X25519 for device wrapping and `PROTOCOL_FLOWS.md` §4.1 references signing with the device key.)*
2. **Operator-authenticated endpoints** (`POST /v1/revoke`, `GET /v1/audit/{cid}`):
   - `Authorization: Bearer <operator_token>`, `PROPOSED` (constant-time verified against server-configured hashed operator secret).

---

## 4. The Seven Endpoints

### Summary Table

| # | Method | Path | Auth | MVD-Critical |
|---|---|---|---|---|
| 1 | `POST` | `/v1/enrol` | Unauthenticated bootstrap + device possession proof over server nonce | Yes |
| 2 | `GET` | `/v1/recipients/{id}/devices` | Device challenge (`⟨challenge⟩ᵈᵉᵛ`) | Yes |
| 3 | `POST` | `/v1/containers` | Device challenge (`⟨challenge⟩ᵈᵉᵛ`) | Yes |
| 4 | `POST` | `/v1/containers/{cid}/sign` | Device challenge (`⟨challenge⟩ᵈᵉᵛ`, recipe-requesting device) | Yes |
| 5 | `POST` | `/v1/licence` | Device challenge (`⟨challenge⟩ᵈᵉᵛ`) | Yes |
| 6 | `POST` | `/v1/revoke` | Issuer operator credential | Yes |
| 7 | `GET` | `/v1/audit/{cid}` | Issuer operator credential | No (build last) |

*(Open note on `/v1/enrol` nonce: `PROTOCOL_FLOWS.md` §4.1 steps 1–2 show the client fetching a single-use 60 s server nonce prior to `POST /v1/enrol`. Flagged **`PROPOSED`** for Atharwa: either expose `GET /v1/enrol` / `GET /v1/enrol/nonce` under the `/v1/enrol` route family, or replace with a signed timestamped proof.)*

---

### Endpoint 1: `POST /v1/enrol`

Registers a device once per OS keystore keypair. Server enforces `present_attrs >= 2` (`MIN_PRESENT_ATTRIBUTES = 2`) and computes `required_agreement = min(4, max(2, present_attrs))`.

**Auth:** None (bootstrap). Request carries proof of possession of `device_pk` over a 60 s single-use server `nonce`.

**Request (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `subject` | string | Non-empty subject identifier (e.g. `"did:safeit:user/1042"`) | Verified (`SPEC.md` §6 `subject`, `PROTOCOL_FLOWS.md` §4.1) |
| `device_pk` | string | Base64url(no-pad) of 32-byte device public key | `PROPOSED` (`PROTOCOL_FLOWS.md` §3) |
| `fingerprint` | array\<object\> | Set of 2–6 unique `{ "attr": string, "hmac": string }` entries; `hmac` is Base64url(32-byte HMAC-SHA256); duplicate `attr` names rejected | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.1; `GUIDE_FACTS.md` §3 `ATTRIBUTE_COUNT = 6`) |
| `nonce` | string | Base64url(no-pad) of 16-byte single-use server nonce (60 s TTL) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.1) |
| `signature` | string | Base64url(no-pad) of 64-byte signature over `nonce || device_pk` | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.1) |

**Response `200 OK` (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `device_id` | string | Base64url(no-pad) of 32-byte `device_id` derived from `device_pk` (domain label `"safeit/v1/device-id"`) | Verified id concept (`SPEC.md` §5.0, `GUIDE_FACTS.md` §5.4); wire encoding `PROPOSED` |
| `pk_fpr` | string | Short fingerprint of `device_pk` for out-of-band comparison | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.2) |
| `enrolled_at` | integer | UTC Unix seconds (`i64`) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3) |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }`.

---

### Endpoint 2: `GET /v1/recipients/{id}/devices`

Resolves a recipient subject identifier to their enrolled devices so the `Encrypter` can seal `share_device_r` to each recipient's `device_pk`.

**Auth:** Device challenge (`⟨challenge⟩ᵈᵉᵛ`) of the calling device.

**Path Parameter:**
- `id` (string, URL-encoded): Recipient `subject` identifier (`PROPOSED` from `PROTOCOL_FLOWS.md` §3).

**Request Body:** None.

**Response `200 OK` (`application/json`):**
Returns a JSON object (or array — `PROPOSED` wrapper `{ "devices": [...] }` vs bare array `[...]`; confirm with Atharwa; bare array matches `PROTOCOL_FLOWS.md` §3 Table 1):

```json
[
  {
    "device_id": "<base64url 32B>",
    "device_pk": "<base64url 32B>",
    "pk_fpr": "<string>",
    "status": "active"
  }
]
```

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `device_id` | string | Base64url(no-pad) of 32-byte `device_id` | Verified concept (`SPEC.md` §5.0); wire encoding `PROPOSED` |
| `device_pk` | string | Base64url(no-pad) of 32-byte public key | `PROPOSED` (`PROTOCOL_FLOWS.md` §3) |
| `pk_fpr` | string | Short out-of-band key fingerprint string | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.2) |
| `status` | string | Enum: `"active"` \| `"revoked"` | `PROPOSED` (`PROTOCOL_FLOWS.md` §3) |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }` — including when `{id}` does not exist ("never no such user").

---

### Endpoint 3: `POST /v1/containers`

Creates a container record on the Policy Server, generates `cid` (UUIDv7) and `server_root_cid` (`OsRng(32)`), derives `share_licence_{r,e}` and `KEK_{r,e}` for all `(r, e)` where `0 <= e < 32`, seals every `KEK_{r,e}` to the sender's `device_pk`, **immediately zeroizes `share_device_r`**, signs the recipe under `"safeit/v1/recipe-sig"`, and returns the **Sealed Recipe**.

**Auth:** Device challenge (`⟨challenge⟩ᵈᵉᵛ`) of the sender's device.

**Request (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `recipients` | array\<object\> | Non-empty list of `{ "device_id": string, "sealed_device_share": string }` where `device_id` is Base64url(32B) and `sealed_device_share` is Base64url(HPKE ciphertext `{share_device_r}ᴴᴾᴷᴱ→S`) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.3; `share_device_r` 32B verified `SPEC.md` §5.0) |
| `policy` | object | Plaintext policy structure: `{ "subject": [string], "rights": [string], "not_before": i64, "not_after": i64, "max_offline_days": u32, "nonce": string }` (`nonce` = Base64url(16B), pending **ADR 0016**) | Fields verified `SPEC.md` §6 (`subject`, `rights`, `not_before`, `not_after`, `max_offline_days`, `nonce` mandatory); exact HTTP transport schema `PROPOSED` |
| `content_hash` | string | Base64url(no-pad) of 32-byte SHA-256 of input content (binds recipe to one file) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, `ARCHITECTURE.md` §1.3) |

**Response `200 OK` (`application/json`) — Sealed Recipe:**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `cid` | string | Base64url(no-pad) of 16-byte UUIDv7 `CONTAINER_ID` | Verified `SPEC.md` §1, §3 (`16 bytes`); JSON string encoding `PROPOSED` |
| `suite_id` | integer | `u16` (`1` = AES-256-GCM, `2` = XChaCha20-Poly1305, `3` = AES-256-GCM-SIV) | Verified `SPEC.md` §1, §4 |
| `chunk_size` | integer | `u64` plaintext bytes per chunk (`4096 <= chunk_size <= 67108864`; default `1048576`) | Verified `SPEC.md` §1, `RECOVERY_NOTES.md` |
| `kdf_salt` | string | Base64url(no-pad) of 16-byte salt | Verified `SPEC.md` §3, §5.0 |
| `argon2` | object | `{ "m": u32, "t": u32, "p": u32 }` (floor `m >= 19456`, `t >= 2`; target `m=65536, t=3, p=4`) | `PROPOSED` (`ARCHITECTURE.md` §1.3; floor verified `GUIDE_FACTS.md` §3) |
| `content_hash` | string | Base64url(no-pad) of 32-byte SHA-256 echoed from request | `PROPOSED` (`ARCHITECTURE.md` §1.3, `PROTOCOL_FLOWS.md` §4.3) |
| `not_before` | integer | UTC Unix seconds (`i64`) | Verified `SPEC.md` §5.2, §6 |
| `not_after` | integer | UTC Unix seconds (`i64`) | Verified `SPEC.md` §5.2, §6 |
| `epoch_len` | integer | `u64` seconds (`max(3600, ceil((not_after - not_before) / 32))`) — note `ARCHITECTURE.md` §1.3 worked value `20250` is erroneous; pending **ADR 0015** | Verified formula `SPEC.md` §5.2 |
| `epoch_count` | integer | `u16` fixed `32` (`EPOCH_COUNT`) | Verified `SPEC.md` §5.2 |
| `recipient_ids` | array\<string\> | Ordered list of Base64url(32-byte `recipient_r` = `HMAC-SHA256(tenant_salt, device_id)`) matching slot order | Verified `SPEC.md` §5.0; JSON field name `PROPOSED` (`ARCHITECTURE.md` §1.3) |
| `kek_epochs` | array\<array\<string\>\> | `[recipients][32]` matrix of Base64url(no-pad) HPKE ciphertexts sealing `KEK_{r,e}` to sender's `device_pk` | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, `ARCHITECTURE.md` §1.3) |
| `wm_seed` | string | Base64url(no-pad) watermark seed | `PROPOSED` (`ARCHITECTURE.md` §1.3) |
| `recipe_digest` | string | Base64url(no-pad) of 32-byte SHA-256 over canonical recipe | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.4) |
| `recipe_sig` | string | Base64url(no-pad) of 64-byte Ed25519 signature under domain label `"safeit/v1/recipe-sig"` | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, `ARCHITECTURE.md` §1.3; label verified `GUIDE_FACTS.md` §5.4) |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }`.

---

### Endpoint 4: `POST /v1/containers/{cid}/sign`

Signs the container transcript with `issuer_sk` (which never leaves the server). Single-use per `cid`; server verifies `cid` was issued to the calling device, is not yet signed (`signed_at IS NULL`), and matches `recipe_digest`.

> **⚠ BLOCKED ON ADR 0014 (Atharwa) — `KNOWN_CONTRADICTIONS.md` #1:**
> `SPEC.md` §9 line 345 defines `Ed25519_Sign(issuer_sk, transcript)` over the **raw transcript** (`"safeit/v1/container-sig" || preamble || PUBLIC_HEADER || KEY_SLOTS || SEALED_POLICY || MERKLE_ROOT_COMMITMENT`). However, `SPEC.md` §9 line 359, `ARCHITECTURE.md` Part 4.1, and `PROTOCOL_FLOWS.md` §3 state the client sends **`sha512(transcript)`**. Ed25519 cannot sign a pre-computed SHA-512 hash unless both sides switch to **Ed25519ph**, or the client sends the raw `transcript`. Both options are represented below as `PROPOSED` until ADR 0014 freezes one.

**Auth:** Device challenge (`⟨challenge⟩ᵈᵉᵛ`), must match the device that received the recipe for `cid`.

**Path Parameter:**
- `cid` (string): Base64url(no-pad) of 16-byte UUIDv7 `CONTAINER_ID` (`PROPOSED` path encoding).

**Request (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `transcript_sha512` | string | Base64url(no-pad) of 64-byte `SHA-512(transcript)` *(if ADR 0014 selects Ed25519ph)* | `PROPOSED` — **BLOCKED ON ADR 0014** |
| `transcript` | string | Base64url(no-pad) of raw transcript bytes *(alternative if ADR 0014 selects pure Ed25519)* | `PROPOSED` — **BLOCKED ON ADR 0014** |
| `recipe_digest` | string | Base64url(no-pad) of 32-byte SHA-256 of the issued recipe | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.4) |

**Response `200 OK` (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `signature` | string | Base64url(no-pad) of 64-byte Ed25519 signature | Verified size `64` bytes (`SPEC.md` §1, §9); JSON wrapper `PROPOSED` |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }`.

---

### Endpoint 5: `POST /v1/licence`

Requests one or more `share_licence_{r,e}` values for a container and device across `[epoch_from, epoch_to]`. Server checks: (1) device enrolled & authenticated, (2) recipient not revoked for `(cid, recipient_r)`, (3) requested epochs satisfy `0 <= epoch_from <= epoch_to <= e(not_after)` (bounded by `e(now)` and `max_offline_days`), and (4) records issuance in `issued_share` and appends to `audit`. Response is HPKE-sealed **to the requesting device's `device_pk`** (`CLAUDE.md` Invariant 3).

**Auth:** Device challenge (`⟨challenge⟩ᵈᵉᵛ`).

**Request (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `cid` | string | Base64url(no-pad) of 16-byte `CONTAINER_ID` | Verified `SPEC.md` §1, §3; JSON encoding `PROPOSED` |
| `device_id` | string | Base64url(no-pad) of 32-byte `device_id` | Verified `SPEC.md` §5.0; JSON encoding `PROPOSED` |
| `epoch_from` | integer | `u64`, `0 <= epoch_from <= 31` | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, `M1-AVINASH.md`) |
| `epoch_to` | integer | `u64`, `epoch_from <= epoch_to <= 31` | `PROPOSED` (`PROTOCOL_FLOWS.md` §3) |

**Response `200 OK` (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `sealed_licence` | string | Base64url(no-pad) of HPKE-sealed blob (`{ share_licence_{r,e} for e in epoch_from..=epoch_to }ᴴᴾᴷᴱ→device`, max 64 KiB per `MAX_SEALED_LICENCE_LEN`) | `PROPOSED` field name; sealing rule verified `CLAUDE.md` Invariant 3, max len `RECOVERY_NOTES.md` |
| `server_time` | integer | UTC Unix seconds (`i64`), signed or covered by response auth if needed | `PROPOSED` (`ARCHITECTURE.md` §5.2) |
| `licence_sig` | string | Base64url(no-pad) of 64-byte Ed25519 signature under `"safeit/v1/licence-sig"` | `PROPOSED` (label verified `GUIDE_FACTS.md` §5.4) |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }`.

---

### Endpoint 6: `POST /v1/revoke`

Marks a recipient as revoked for a container (`cid`). Revocation is **forward-acting**: the server stops deriving `share_licence_{r,e}` for `e >= effective_from_epoch`. Does not affect already-issued shares or open sessions ("the next open fails").

**Auth:** Issuer operator credential (`Authorization: Bearer ...`, `PROPOSED`).

**Request (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `cid` | string | Base64url(no-pad) of 16-byte `CONTAINER_ID` | Verified `SPEC.md` §1, §3; JSON encoding `PROPOSED` |
| `recipient_r` | string | Base64url(no-pad) of 32-byte `HMAC-SHA256(tenant_salt, device_id)` | Verified `SPEC.md` §5.0; JSON encoding `PROPOSED` |
| `reason` | string | Non-empty operator reason string (stored in `revocation` & `audit`) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §5) |

**Response `200 OK` (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `revoked_at` | integer | UTC Unix seconds (`i64`) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.8) |
| `effective_from_epoch` | integer | `u64` (`e(revoked_at)`, `0 <= effective_from_epoch <= 31`) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §4.8) |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }`.

---

### Endpoint 7: `GET /v1/audit/{cid}` *(Non-MVD — Build Last)*

Retrieves hash-chained, server-signed audit log entries for container `cid`.

**Auth:** Issuer operator credential (`Authorization: Bearer ...`, `PROPOSED`).

**Path Parameter:**
- `cid` (string): Base64url(no-pad) of 16-byte `CONTAINER_ID` (`PROPOSED`).

**Query Parameter:**
- `since` (integer, optional): `u64` `seq` cursor or UTC Unix seconds (`PROPOSED` — confirm with Atharwa whether `since` filters by `seq` or `at` timestamp).

**Response `200 OK` (`application/json`):**

| Field | Type | Encoding / Constraint | Status |
|---|---|---|---|
| `cid` | string | Base64url(no-pad) of 16-byte `CONTAINER_ID` | Verified `SPEC.md` §1; JSON encoding `PROPOSED` |
| `entries` | array\<object\> | Ordered list of audit records: `{ "seq": u64, "device_id": string, "event": string, "at": i64, "prev_hash": string, "entry_hash": string, "sig": string }` (`prev_hash`, `entry_hash` Base64url(32B); `sig` Base64url(64B) under `"safeit/v1/audit-sig"`) | `PROPOSED` (`PROTOCOL_FLOWS.md` §3, §5; label verified `GUIDE_FACTS.md` §5.4) |

**Failure:** `403 Forbidden` `{ "err": "denied", "ref": "<8-hex>" }`.

---

## 5. Open Confirmations Required from Atharwa

Before M5 (`server/`) implementation starts, confirm all `PROPOSED` items and resolve the three `KNOWN_CONTRADICTIONS.md` blockers:

1. **ADR 0014 (`POST /v1/containers/{cid}/sign`):** Choose raw `transcript` (pure Ed25519) vs `transcript_sha512` (Ed25519ph end-to-end).
2. **ADR 0015 (`epoch_len` & boundaries):** Confirm `epoch_len = max(3600, ceil(window / 32))` and clarify inclusive/exclusive boundary behaviour when `t == not_after` or `e(t) == 31`.
3. **ADR 0016 (`policy.nonce`):** Confirm placement and inclusion of mandatory 16-byte `nonce` inside `policy` in `POST /v1/containers` and `SEALED_POLICY`.
4. **Device auth key type & headers:** Confirm `X-SafeIT-*` challenge headers and whether the device keystore holds an Ed25519 signing key alongside X25519 (or XEdDSA).
5. **Enrolment nonce retrieval:** Confirm `GET /v1/enrol/nonce` (or `GET /v1/enrol`) for `PROTOCOL_FLOWS.md` §4.1 steps 1–2.
6. **Audit `since` parameter & `GET /v1/recipients/{id}/devices` wrapper:** Confirm whether `since` is a `seq` ID or Unix timestamp, and whether device lookup returns a bare JSON array or `{ "devices": [...] }`.

---

## 6. Master Field Reference Table

When coding the Java Policy Server (M5) and Rust HTTP client, implement **strictly** against this table.

| Field Name | Endpoint(s) | Wire Type | Encoding / Format | Source Document & Status |
|---|---|---|---|---|
| `err` | All (403 error) | string | Constant `"denied"` | `CLAUDE.md` Inv. 5; `PROTOCOL_FLOWS.md` §6 (`PROPOSED` JSON key) |
| `ref` | All (403 error) | string | 8 lowercase hex chars, `SecureRandom`, uncorrelated | `CLAUDE.md` Inv. 5; `PROTOCOL_FLOWS.md` §6 (`PROPOSED`) |
| `subject` | `POST /v1/enrol`, `POST /v1/containers` (`policy`) | string / array\<string\> | UTF-8 subject identifier (e.g. `"did:safeit:user/1042"`) | `SPEC.md` §6 (Verified in policy); `PROTOCOL_FLOWS.md` §3 (`PROPOSED` on enrol) |
| `device_pk` | `POST /v1/enrol`, `GET /v1/recipients/{id}/devices` | string | Base64url(no-pad), 32 bytes | `PROTOCOL_FLOWS.md` §3, §4.1 (`PROPOSED`) |
| `fingerprint` | `POST /v1/enrol` | array\<object\> | 2–6 unique `{ "attr": string, "hmac": b64url(32B) }` | `PROTOCOL_FLOWS.md` §3, §4.1; `GUIDE_FACTS.md` §3 (`PROPOSED`) |
| `nonce` | `POST /v1/enrol`, `POST /v1/containers` (`policy`) | string | Base64url(no-pad), 16 bytes | `SPEC.md` §6 (Mandatory in policy; ADR 0016); `PROTOCOL_FLOWS.md` §3 (`PROPOSED` on enrol) |
| `signature` | `POST /v1/enrol`, `POST /v1/containers/{cid}/sign` | string | Base64url(no-pad), 64 bytes (Ed25519) | `SPEC.md` §1, §9 (64B verified); `PROTOCOL_FLOWS.md` §3 (`PROPOSED` JSON key) |
| `device_id` | `POST /v1/enrol`, `GET .../devices`, `POST /v1/containers`, `POST /v1/licence`, `GET /v1/audit/{cid}` | string | Base64url(no-pad), 32 bytes | `SPEC.md` §5.0 (concept verified); `PROTOCOL_FLOWS.md` §3 (`PROPOSED` wire format) |
| `pk_fpr` | `POST /v1/enrol`, `GET /v1/recipients/{id}/devices` | string | UTF-8 short fingerprint | `PROTOCOL_FLOWS.md` §3, §4.2 (`PROPOSED`) |
| `enrolled_at` | `POST /v1/enrol` | integer | UTC Unix seconds (`i64`) | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `id` | `GET /v1/recipients/{id}/devices` | string (path) | URL-encoded UTF-8 `subject` | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `status` | `GET /v1/recipients/{id}/devices` | string | `"active"` \| `"revoked"` | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `recipients` | `POST /v1/containers` | array\<object\> | `[{ "device_id": b64url(32B), "sealed_device_share": b64url }]` | `SPEC.md` §5.0 (`share_device_r` 32B verified); `PROTOCOL_FLOWS.md` §3 (`PROPOSED` structure) |
| `policy` | `POST /v1/containers` | object | `{ subject, rights, not_before, not_after, max_offline_days, nonce }` | `SPEC.md` §6 (Verified fields); HTTP wrapper `PROPOSED` |
| `rights` | `POST /v1/containers` (`policy`) | array\<string\> | `["view"]` (v1 Read only) | `SPEC.md` §6; `GLOSSARY.md` §3 (Verified) |
| `not_before` | `POST /v1/containers` (`policy` & recipe) | integer | UTC Unix seconds (`i64`) | `SPEC.md` §5.2, §6 (Verified) |
| `not_after` | `POST /v1/containers` (`policy` & recipe) | integer | UTC Unix seconds (`i64`) | `SPEC.md` §5.2, §6 (Verified) |
| `max_offline_days` | `POST /v1/containers` (`policy`) | integer | `u32` days | `SPEC.md` §6 (Verified) |
| `content_hash` | `POST /v1/containers` (req & resp) | string | Base64url(no-pad), 32-byte SHA-256 | `ARCHITECTURE.md` §1.3; `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `cid` | `POST /v1/containers`, `.../sign`, `POST /v1/licence`, `POST /v1/revoke`, `GET /v1/audit/{cid}` | string | Base64url(no-pad), 16-byte UUIDv7 | `SPEC.md` §1, §3 (16B UUIDv7 verified); JSON encoding `PROPOSED` |
| `suite_id` | `POST /v1/containers` (resp) | integer | `u16` (`1`, `2`, `3`) | `SPEC.md` §1, §4 (Verified) |
| `chunk_size` | `POST /v1/containers` (resp) | integer | `u64` bytes (`4096`..`67108864`) | `SPEC.md` §1; `RECOVERY_NOTES.md` (Verified) |
| `kdf_salt` | `POST /v1/containers` (resp) | string | Base64url(no-pad), 16 bytes | `SPEC.md` §3, §5.0 (Verified) |
| `argon2` | `POST /v1/containers` (resp) | object | `{ "m": u32, "t": u32, "p": u32 }` | `ARCHITECTURE.md` §1.3 (`PROPOSED`); floor `GUIDE_FACTS.md` §3 |
| `epoch_len` | `POST /v1/containers` (resp) | integer | `u64` seconds (`>= 3600`) | `SPEC.md` §5.2 (Verified formula; ADR 0015) |
| `epoch_count` | `POST /v1/containers` (resp) | integer | `u16` fixed `32` | `SPEC.md` §5.2 (Verified) |
| `recipient_ids` | `POST /v1/containers` (resp) | array\<string\> | Base64url(no-pad), 32-byte `recipient_r` | `SPEC.md` §5.0 (32B HMAC verified); JSON key `PROPOSED` (`ARCHITECTURE.md` §1.3) |
| `kek_epochs` | `POST /v1/containers` (resp) | array\<array\<string\>\> | `[r][32]` Base64url(no-pad) HPKE ciphertexts | `PROTOCOL_FLOWS.md` §3; `ARCHITECTURE.md` §1.3 (`PROPOSED`) |
| `wm_seed` | `POST /v1/containers` (resp) | string | Base64url(no-pad) watermark seed | `ARCHITECTURE.md` §1.3 (`PROPOSED`) |
| `recipe_digest` | `POST /v1/containers` (resp), `.../sign` (req) | string | Base64url(no-pad), 32-byte SHA-256 | `PROTOCOL_FLOWS.md` §3, §4.4 (`PROPOSED`) |
| `recipe_sig` | `POST /v1/containers` (resp) | string | Base64url(no-pad), 64-byte Ed25519 sig (`safeit/v1/recipe-sig`) | `PROTOCOL_FLOWS.md` §3; `ARCHITECTURE.md` §1.3 (`PROPOSED`) |
| `transcript_sha512` / `transcript` | `POST /v1/containers/{cid}/sign` | string | Base64url(no-pad), 64B digest or raw bytes | `SPEC.md` §9; `KNOWN_CONTRADICTIONS.md` #1 (`PROPOSED` — ADR 0014) |
| `epoch_from` | `POST /v1/licence` | integer | `u64`, `0 <= epoch_from <= 31` | `PROTOCOL_FLOWS.md` §3; `M1-AVINASH.md` (`PROPOSED`) |
| `epoch_to` | `POST /v1/licence` | integer | `u64`, `epoch_from <= epoch_to <= 31` | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `sealed_licence` | `POST /v1/licence` (resp) | string | Base64url(no-pad) HPKE blob (`<= 65536` B) | `CLAUDE.md` Inv. 3; `RECOVERY_NOTES.md` (max len verified; key `PROPOSED`) |
| `server_time` | `POST /v1/licence` (resp) | integer | UTC Unix seconds (`i64`) | `ARCHITECTURE.md` §5.2 (`PROPOSED`) |
| `licence_sig` | `POST /v1/licence` (resp) | string | Base64url(no-pad), 64B Ed25519 sig (`safeit/v1/licence-sig`) | `GUIDE_FACTS.md` §5.4 label (`PROPOSED` wire field) |
| `recipient_r` | `POST /v1/revoke` | string | Base64url(no-pad), 32-byte HMAC | `SPEC.md` §5.0 (Verified); `PROTOCOL_FLOWS.md` §3 (`PROPOSED` wire key) |
| `reason` | `POST /v1/revoke` | string | UTF-8 reason string | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `revoked_at` | `POST /v1/revoke` (resp) | integer | UTC Unix seconds (`i64`) | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `effective_from_epoch` | `POST /v1/revoke` (resp) | integer | `u64`, `0 <= e <= 31` | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `since` | `GET /v1/audit/{cid}` (query) | integer | `u64` cursor or Unix seconds | `PROTOCOL_FLOWS.md` §3 (`PROPOSED`) |
| `entries` | `GET /v1/audit/{cid}` (resp) | array\<object\> | `[{ seq, device_id, event, at, prev_hash, entry_hash, sig }]` | `PROTOCOL_FLOWS.md` §3, §5 (`PROPOSED`) |
