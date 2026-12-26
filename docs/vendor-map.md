# Vendor reference map

## BlackBerry

- [Current SDK downloads](https://developers.blackberry.com/us/en/resources/downloads) and [archived bridge](https://github.com/blackberry/BlackBerry-Dynamics-React-Native-SDK). Track the downstream Expo 59 patch series separately from vendor releases.
- [SwiftPM manifest](https://github.com/blackberry/BlackBerry-Dynamics-iOS-SDK/blob/main/Package.swift), [iOS samples](https://github.com/blackberry/BlackBerry-Dynamics-iOS-Samples), [Android samples](https://github.com/blackberry/BlackBerry-Dynamics-Android-Samples) and [migration validators](https://github.com/blackberry/BlackBerry-Dynamics-SDK-migration-toolkit). Use vendor activation and managed storage before attempting wrappers.
- [UEM REST](https://developer.blackberry.com/files/bws/reference/blackberry_uem_12_25_rest/gettingStarted.html) belongs on the server. Check the deployed version. Use the linked deployment and Access references in the integration plan for managed PWAs.

## QNX SDP 8

| Owner | Official reference | What to verify |
|---|---|---|
| Service | [Custom permissions](https://qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/secpol_check_permission.html) | Reject denied requests on connected channels |
| System | [Policy events](https://qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/manual/secpol_event_monitor.html) | Check coverage before displaying activity |
| Provider | [Random service](https://qnx.com/developers/docs/8.0/com.qnx.doc.security.system/topic/manual/random.html) | Validate initialization before cryptographic use |
| Image | [Packet filtering](https://qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.io_sock/topic/overview_Filtering.html) | Confirm effective rules after reboot |
| Board | [DMA isolation](https://qnx.com/developers/docs/8.0/com.qnx.doc.smmuman.user/topic/arch/dma.html) | Verify hardware mappings per board |
| Release | [Software Center manifests](https://www.qnx.com/developers/docs/qsc/com.qnx.doc.qsc.user_guide/topic/manifest_reports_generate_manifest.html) | Compare installed tools and shipped files |

## Dependencies

Check [QNX ports](https://github.com/qnx-ports/build-files) and [custom image builds](https://gitlab.com/qnx/custom-target-image-builds) before maintaining a port. Record source, checksum, license, platform, release, tested scope and unresolved gaps. Never commit signing keys, licensed binary archives or production credentials.
