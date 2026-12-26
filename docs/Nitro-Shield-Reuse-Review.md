# Nitro Shield | Reuse decisions
26 December 2026 · Companion to the official SDK plan and repository inventory

**Start with the vendor samples.** The first deliverable should run a protected file operation in the vendor app and the same operation in Expo 59. Add Nitro v1 glue only for a proven missing binding. Keep native consumers independent of React Native and keep the QNX adapter independent of Marathon.

## Scope and confidence

The inventory includes GitHub repository searches with forks enabled for blackberry (167), qnx (21) and qnx-ports (279), plus 141 projects from the public QNX GitLab group including subgroups. The 161 QNX build index rows include repeated projects, versions and links to upstream. They are separate from the 608 repository listings. Mirrors can overlap. Archive state is metadata, never a support guarantee.

The review screened names, inspected selected documentation in 24 repositories and examined the iOS Swift manifest. The spreadsheet's triage field is keyword based. A blank match does not exclude relevant functionality. This is not a scan of every source tree or dependency. No proprietary SDK downloads, entitlement checks, builds or device tests were performed.

## Decisions for the next implementation pass

| Area | Reuse first | Verification before adding code |
|---|---|---|
| iOS | [BlackBerry Swift manifest](https://github.com/blackberry/BlackBerry-Dynamics-iOS-SDK/blob/main/Package.swift) lists BlackBerryDynamics, GSEProvider and BlackBerryDynamicsAutomatedTestSupportLibrary. Observed binary version 15.3.8766.41 | Check dependency ownership in the native and Expo hosts. Use the test library in test targets only. Avoid linking a second runtime through SwiftPM alongside a vendor-managed integration |
| Native migration | [Dynamics migration toolkit](https://github.com/blackberry/BlackBerry-Dynamics-SDK-migration-toolkit) includes Android and iOS validators and templates | Review scripts locally, run against disposable app copies and review findings before writing custom migration checks |
| Secure file and database access | [Android examples](https://github.com/blackberry/BlackBerry-Dynamics-Android-Samples) and [iOS examples](https://github.com/blackberry/BlackBerry-Dynamics-iOS-Samples) | Compare the vendor sample with Expo 59 for locked, authorized and revoked access. Confirm the actual SDK version and entitlement in both |
| React Native | [Current distribution](https://developers.blackberry.com/us/en/resources/downloads) and [15.0 reference](https://docs.blackberry.com/en/blackberry-dynamics-sdk/15.x/blackberry-dynamics-sdk-for-react-native/blackberry-dynamics-sdk-for-react-native-release-notes/blackberry-dynamics-sdk-for-react-native-version-15.0) | Inventory Base, Networking, WebView, Clipboard, SQLite, Async Storage and AppKinetics before introducing any Nitro wrapper. Retain fork patches for Expo 59 only where necessary and permitted |
| Management and messaging | BWS, Spark, Workspaces, legacy Android WebSocket and the public RN repositories were marked archived | Use the deployed UEM version's APIs. Require a maintained messaging SDK and entitlement before promising end-to-end chat. AppKinetics covers managed app exchange |
| QNX build | [Port index](https://github.com/qnx-ports/build-files), including Rust, OpenSSL, GnuTLS, libssh2 and s2n-tls | Check the installed SDP first. A build recipe proves neither shipping support nor the active provider. Prefer qcrypto for the QNX crypto path. Do not bundle every listed library |
| QNX image | [Pi 4 BSP](https://github.com/qnx/bsp_raspberrypi-bcm2711-rpi4), [Pi 5 BSP](https://github.com/qnx/bsp_raspberrypi-bcm2712-rpi5) and [image builds](https://gitlab.com/qnx/custom-target-image-builds) | Compare build manifests and image policy. Validate Pi 400 separately. No equivalent R1 support was established here |
| QNX security | [Official guide](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/manual/security_features.html) | Map each capability to the installed library and an actual device test. Keep privileged operations outside app bindings |

## QNX additions to the original plan

1. Use libsecpol custom permissions for operation checks, separate from channel admission. Test a connected caller with insufficient permissions. Verify the intended policy is active.
2. Check libsecpolev and secpolmonitor for policy diagnostics before building event collection. Establish event coverage and dropped-event handling before claiming a complete audit trail.
3. Verify the QNX random service and qcrypto provider. Test Power-Safe encryption domains, lock behavior and migration of preexisting files. Keep key custody and recovery distinct from encryption support.
4. Assign io-sock PF and pfctl, POSIX permissions, ACLs, restricted /proc, service identities, remote authentication and removal of production qconn to the image owner. Verify actual firewall rules and production executable hardening.
5. Assign SMMUMAN and boot-chain evidence to each board owner. Verify device mappings, recovery and actual hardware support before reporting DMA isolation.

## Remaining evidence

The default-branch search across mikevocalz/Marathon-Shell, react-native-qnx and nitro-forge sampled secpol, qcrypto, secpolev, BlackBerryDynamics, smmuman and fsevmgr. A log line or CLI reference does not establish product integration. Include active feature branches in a follow-up manifest comparison.

Collect the BlackBerry SDK module manifests, Gradle resolved graph, Swift Package.resolved and any Podfile.lock, the UEM entitlement list, [QNX Software Center reports](https://www.qnx.com/developers/docs/qsc/com.qnx.doc.qsc.user_guide/topic/manifest_reports_generate_manifest.html), BSP buildfiles and physical image manifests. Record provider, version, target, rights, existing consumer, missing binding and pass/fail evidence per feature. Until those inputs are available, leave unsupported or unknown capabilities explicit.
