# flashvoice-utils

System-information utilities used for presentation and platform adaptation. The crate exposes the runtime platform, target and CPU architectures, operating-system version, locale, and time zone. It does not read stable machine identifiers, MAC addresses, or host names and does not create a device fingerprint.

```rust
use flashvoice_utils::get_system_info;

let info = get_system_info();
println!("Platform: {}", info.platform);
println!("Architecture: {}", info.target_arch);
println!("OS version: {}", info.os_version);
```

Licensed under Apache-2.0.
