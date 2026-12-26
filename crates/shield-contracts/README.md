# Provider observations

This crate reports capability status for one session. It has no platform dependencies. It performs no authentication, encryption or device checks. Keep observations private to a single adapter instance, tenant, user and resource. Invalidate them on identity or policy changes.

For a managed operation, call the required vendor API directly. Require current authorization at the point of use. Never choose a different provider from a diagnostic result. A consumer may display readiness only when the provider has returned current evidence for the requested operation. A client-supplied observation is untrusted.

Run `cargo test --workspace --locked` from the repository root. Device validation and vendor SDK integration are separate work.
