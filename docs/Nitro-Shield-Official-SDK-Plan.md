# Nitro Shield | Official SDK integration plan

26 December 2026 · Engineering proposal · Target Expo SDK 59 and Nitro Modules v1

**Decision.** Start from the current BlackBerry distribution and the QNX SDP installed for each device. Keep Expo 59 as the integration target. Maintain a downstream fork of editable bridge code where permitted. A successful fork build establishes local compatibility only. Vendor support and device validation are separate claims.

## 1. What we own

Nitro Shield is an independent repository. Native apps can adopt the relevant vendor SDK directly. Rust holds small shared types for capability reporting, errors and redacted diagnostics. No Rust reimplementation of the vault, cryptography, policy engine, enterprise transport or device management. Introduce a shared interface only after a real vendor call works in its own sample.

| Proposed repository area | Responsibility | Must stay out |
|---|---|---|
| contracts | Provider ID, scope, evidence time, status, reason, SDK version | Tokens, keys, file contents and admin credentials |
| adapters/dynamics-ios and dynamics-android | Vendor initialization, authorization callbacks and vendor-backed operations | QNX and React Native dependencies |
| bindings/react-native | Official modules first. Nitro v1 for missing application bindings only | A second SDK initialization or competing app lifecycle owner |
| adapters/qnx | Small C shim built against actual SDP headers, narrow Rust FFI | Marathon UI, JavaScript privileges and hard-coded device policy |
| services/uem | Server-side enterprise administration | Client-accessible admin tokens |
| web | Managed Access deployment instructions and safe status display | Claims that WASM can enforce OS policy |
| examples and tests | Native samples, Expo 59 app and standalone QNX client | Production identities and signing material |

A consumer names the provider and required scope. For example, “Dynamics managed file” must resolve to the authorized Dynamics store. An unavailable provider, locked user, missing entitlement, stale authorization or unsupported target returns a distinct error and performs no write. Never route failed managed operations to MMKV, ordinary SQLite, browser storage or the default network client. The native service or vendor runtime decides authorization on each operation. JavaScript status is informational.

## 2. Acquisition and fork strategy

1. Obtain the [current Dynamics React Native distribution](https://developers.blackberry.com/us/en/resources/downloads) through the client or partner account. The [public BlackBerry repository](https://github.com/blackberry/BlackBerry-Dynamics-React-Native-SDK) is archived and points to that portal. Do not use its old dependency pins as the baseline.
2. Record the release, archive checksum, actual package.json names, module versions, native dependency coordinates, notices and modification and redistribution terms. Inspect licenses separately for the archived source, downloaded modules, native frameworks and samples. Keep vendor archives and binaries out of public packages. No distribution rights have been verified.
3. Keep a pristine vendor snapshot where permitted. Maintain a fork branch for Expo 59 with separate commits for configuration, build tooling, lifecycle and data protection. If the current bridge cannot be modified, fork only source with explicit rights or maintain our own host integration around the unmodified official native SDKs. Never patch proprietary binaries. Preserve notices and distinguish downstream builds.
4. Pin Expo 59’s resolved React Native, Hermes, Nitro, Node, JDK, Gradle, Android plugin, Xcode and native SDK versions in a build manifest. Use Bun for our workspace where practical. Preserve vendor scripts and their documented package manager in the reference sample until equivalent output is demonstrated.
5. Run an unmodified vendor sample alongside the Expo 59 fork. Review each vendor update against pristine source, replay small patches, rerun identical tests and record regressions. Keep the previous validated adapter and supported native SDK pair available for recovery. Never recover by disabling enforcement.

**Verified reference, not a version ceiling.** Dynamics RN 15.0 lists Base 2.0.0, React Native 0.84–0.86, Expo 57 validation, Android 13+ with Java 17 and iOS 18+ with Xcode 16–26 and dynamic frameworks. Expo 58 is explicitly excluded and 59 is unlisted. Recheck the downloaded distribution before choosing pins. Use a native development build, never Expo Go. Keep Expo configuration confined to the example or consuming app. [1–2]

## 3. BlackBerry implementation map

The names below follow the vendor documentation. Resolve install paths from the downloaded package. They are not assumed public npm coordinates. [1, 3–8]

| Requirement | Official mechanism | Acceptance evidence |
|---|---|---|
| Managed lifecycle | BlackBerry-Dynamics-for-React-Native-Base and native Dynamics runtime | Register Base once, activate a test user, lock, resume, revoke and reject access before authorization |
| Files and databases | iOS GDFileManager, Android com.good.gd.file and com.good.gd.database. RN BlackBerry-Dynamics-for-React-Native-Async-Storage and BlackBerry-Dynamics-for-React-Native-SQLite-Storage | Write synthetic records, reopen after restart, verify denial after lock, inspect caches and exports for cleartext |
| Enterprise transport | Base on iOS and BlackBerry-Dynamics-for-React-Native-Networking on Android for supported RN fetch, XHR and WebSocket paths | Reach a test enterprise endpoint, withdraw permission and verify no direct retry. Test native Rust, custom fetch, image loads and downloads separately before allowing them |
| Clipboard and text | Dynamics iOS integration, Android DLP integration and BlackBerry-Dynamics-for-React-Native-Clipboard | Test managed-to-unmanaged and reverse transfers under both policy settings, including Tron inputs, selections and custom editors |
| Embedded browsing | BlackBerry-Dynamics-for-React-Native-WebView | Test managed navigation, downloads and external links only in apps needing embedded browsing |
| Managed app exchange | BlackBerry-Dynamics-for-React-Native-AppKinetics | Exchange a test document between two authorized apps and reject an unauthorized receiver. This is inter-app communication, not a messenger |
| Enterprise administration | BlackBerry UEM Web Services REST for the deployed tenant version [9] | Read-only inventory first. Verify roles, enrollment, supported actions and audit output before enabling any command |
| Managed web | BlackBerry Access Secure Enterprise Browser for supported browser-only PWAs [10] | Test the actual PWA under managed policy and in an ordinary browser. Report managed status only from trustworthy evidence |

**Expo fork work.** Run clean prebuild twice and compare generated changes. Verify app startup callbacks, iOS dynamic framework embedding and signing, Android manifest and Gradle registration, autolinking and release builds. For Expo Android set the vendor Base option androidDlp to true and verify the generated integration. Keep the vendor bare Android DLP script in the bare sample only. Exercise Nitro and the official modules together under Hermes. Test on physical devices after backgrounding, process death and a policy change. Do not assume a custom Nitro networking or storage path inherits Dynamics protections.

**Tenant setup.** Use a dedicated UEM test environment. Register a test app entitlement and version, assign the app and policy to a test group and activate synthetic identities. Verify licenses and access with the tenant owner. Keep administrative calls on a separate backend with a scoped service identity. Separate app revocation, work-data removal and whole-device wipe. Do not expose wipe through general app bindings. Any destructive test requires explicit approval and a disposable enrolled device.

## 4. QNX implementation map

Build a standalone native sample before Marathon or React Native QNX integration. Use the official QNX SDP 8.0 documentation [11–16] and verify exact headers, libraries, utilities, board packages and distribution rights against the installed maintenance release. Keep BSP configuration with the system integrator.

| Official facility | Implementation owner and integration | Acceptance test |
|---|---|---|
| libsecpol and secpol_transition_type() | Native process launcher selects a reviewed type before untrusted application code runs | Missing policy or failed transition stops startup. Verify distinct identities for app, shell and services |
| secpol_resmgr_attach() | QNX resource manager registers a typed endpoint. Authorize each request from OS-supplied identity and operation scope | Test permitted and denied clients, revoked access and malformed requests. Connection alone does not grant operations |
| secpolgenerate, secpolcompile, secpolpush | Image team observes required access in a development image, reviews privileges, compiles policy and loads it through the approved boot path | Rebuild from reviewed source, verify enforced policy and exercise both allowed and denied operations on board |
| libqcrypto | QNX adapter uses the installed provider configuration and supported vendor APIs | Record selected provider and supported operations. Run published correctness vectors and ensure missing required provider fails closed. Hardware key protection needs independent evidence |
| Pathtrust and QNX Trusted Disk | Image team configures trusted executable paths and integrity-protected content | Test approved and unapproved native libraries and damaged disposable image fixtures. Test interpreted bundles separately |
| Secure boot | Board owner verifies the device-specific chain through the initial system image | Require board evidence and a validated recovery path. No irreversible provisioning in the SDK project |

**Reuse existing work.** Recheck [Marathon #121](https://github.com/mikevocalz/Marathon-Shell/pull/121) and [#122](https://github.com/mikevocalz/Marathon-Shell/pull/122) for policy transitions, [#123](https://github.com/mikevocalz/Marathon-Shell/pull/123) and [#124](https://github.com/mikevocalz/Marathon-Shell/pull/124) for payload verification and rollback, and [#125](https://github.com/mikevocalz/Marathon-Shell/pull/125) for access tests. Review [RN QNX #322](https://github.com/mikevocalz/react-native-qnx/pull/322) for binary checks. These are integration leads, not evidence of complete enforcement. Separate pages inside one process do not provide a per-app OS boundary. Validate Pi 400, Pi 5 and R1 independently.

## 5. Disposition of earlier feature promises

| Earlier request | Delivery decision |
|---|---|
| Vault, Locker, work files, managed clipboard | Use official Dynamics storage and DLP only for covered data paths. A personal file locker UI remains a consumer feature |
| Balance, separate profiles, cross-profile restrictions | Verify enrollment and platform profile support per tenant. An app container alone does not establish two OS profiles |
| DTEK-style posture, Privacy Shade, sensor history, Lockdown | No direct equivalent established in the reviewed APIs. Show individually sourced facts only. No invented score or global protection switch |
| Per-app VPN, firewall, USB restrictions, remote lock and wipe | Qualify each against the specific UEM platform and activation type or QNX image control. Secure app networking alone is insufficient |
| BBM-style end-to-end messaging, certificate lifecycle, attestation, hardware keys | Require separate official product/API evidence, licensing and tests. Leave unavailable until identified |
| App signing, Hermes verification, update recovery and rollback | System release pipeline owns these. Require separate signed release and recovery evidence. Do not infer them from QTD or Dynamics |
| General browser, desktop, XR, Node and Bun | Allow independent consumers of contracts. No Dynamics runtime claim without an official supported platform path. UEM administrative features remain server-only |

## 6. Proposed pull requests and release order

| Order | Deliverable | Merge evidence |
|---|---|---|
| 01 | Vendor inventory, licensing record and independent repository boundaries | Verify artifact provenance and scan public package contents for proprietary files |
| 02A | Dynamics native samples and Expo 59 integration fork | Clean iOS and Android release builds, repeatable prebuild and working activation with no duplicate initialization |
| 02B | Standalone QNX client and resource manager | Link against real SDP, record runtime policy and paired allow/deny tests on target |
| 03 | Shared Rust contracts and optional Nitro v1 facade | Native-only build without RN, web build without native libraries, unsupported operation tests and matching error behavior |
| 04 | Dynamics storage, transport, DLP and app exchange | Test both operating systems with live UEM policy changes and synthetic data. Verify logs, backups, temporary files and crash reports |
| 05 | UEM read-only backend and managed PWA example | Verify admin scope, tenant separation and Access versus ordinary browser behavior |
| 06 | Marathon consumer and image qualification | Independently record operating system evidence per device and distinguish simulated, host-tested and hardware-tested results |

Run 02A and 02B independently. Ship only individually qualified capabilities. For each result record SDK and fork revision, target OS and device, policy version, test identity class, expected and observed outcome, time, evidence location and reviewer. Re-run affected tests after SDK, board, RN or policy changes. Missing hardware or tenant evidence keeps that capability unverified without blocking unrelated targets.

**First demonstration.** Activate an Expo 59 test app, save a synthetic work note through Dynamics, forbid export through policy, lock the app and verify access stops. Independently demonstrate a native QNX client that can open its approved service while a second identity is denied. Neither demo depends on Marathon.

## Official references

1. [BlackBerry Dynamics SDK for React Native version 15.0](https://docs.blackberry.com/en/blackberry-dynamics-sdk/15.x/blackberry-dynamics-sdk-for-react-native/blackberry-dynamics-sdk-for-react-native-release-notes/blackberry-dynamics-sdk-for-react-native-version-15.0)
2. [Software lifecycle: BlackBerry Dynamics SDK](https://docs.blackberry.com/en/compatibility-and-software-lifecycle/lifecycle-and-compatibility/enterprise-software-lifecycle/software-lifecycle-blackberry-dynamics-sdk)
3. [Deploying your BlackBerry Dynamics app](https://docs.blackberry.com/en/blackberry-dynamics-sdk/15.x/blackberry-dynamics-sdk-for-ios/blackberry-dynamics-sdk-for-ios-development-guide/deploying-your-blackberry-dynamics-app)
4. [Add an internal BlackBerry Dynamics app entitlement](https://docs.blackberry.com/en/blackberry-uem/12.24/administration/managing-apps/adding-apps-to-the-app-list/adding-internal-blackberry-dynamics-apps-to-the-app-list/add-an-internal-blackberry-dynamics-app-entitlement)
5. [BlackBerry Dynamics: GDFileManager Class Reference](https://developer.blackberry.com/files/blackberry-dynamics/ios/interface_g_d_file_manager.html)
6. [BlackBerry Dynamics: NSURLSession Support](https://developer.blackberry.com/devzone/files/blackberry-dynamics/ios/nsurlsession_support.html)
7. [BlackBerry Dynamics: Package com.good.gd.file](https://developer.blackberry.com/files/blackberry-dynamics/android/namespacecom_1_1good_1_1gd_1_1file.html)
8. [BlackBerry Dynamics: Package com.good.gd.database](https://developer.blackberry.com/devzone/files/blackberry-dynamics/android/namespacecom_1_1good_1_1gd_1_1database.html)
9. [BlackBerry UEM Web Services](https://developer.blackberry.com/files/bws/reference/blackberry_uem_12_25_rest/gettingStarted.html)
10. [Use PWAs with BlackBerry Access Secure Enterprise Browser](https://docs.blackberry.com/en/blackberry-access-secure-enterprise-browser/150.x/administration/blackberry-access-secure-enterprise-browser-administration-guide/getting-started-with-blackberry-access-secure-enterprise-browser/use-pwas-with-blackberry-access-secure-enterprise-browser)
11. [secpol_transition_type()](https://qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/secpol_transition_type.html)
12. [secpol_resmgr_attach()](https://qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/secpol_resmgr_attach.html)
13. [Implementing security policies](https://qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/manual/using_security_policies.html)
14. [Pathtrust](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/manual/pathtrust.html)
15. [QNX Trusted Disk](https://qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.sys_arch/topic/fsys_qtd.html)
16. [QNX Cryptography Library](https://qnx.com/developers/docs/8.0/com.qnx.doc.qnxos.qcrypto/topic/manual/qcrypto.html)

