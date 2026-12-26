---
name: shield-provider-review
description: Review Nitro Shield security integrations, vendor reuse, provider boundaries and release evidence.
---

Identify the deployed vendor version and exact API first. Check the official distribution, native examples and licenses. Document the missing behavior before writing an adapter. Keep QNX, Dynamics, server management and portable Rust distinct.

Trace one allowed operation and one denied operation through the actual provider. Include revocation, unavailable providers, stale authorization, errors and storage or transport bypasses. Keep secrets out of logs and return values. Never silently fall back to unmanaged storage or networking.

Record target, version, test method, evidence and unresolved gaps. Distinguish host fixtures from licensed SDK and physical device results. Require explicit authorization for destructive operations.
