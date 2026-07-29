# Threema Android PoC Code

The `threema-android/` directory contains
the modified Threema Android client (based
on version `6.3.0-1113`: commit `5c202d9ffd42be441b893795c4f07151b10c5bba`,
tagged `6.3.0-1113`). The README inside it
explains the modifications made to the client.

Build dependencies include:
- Android SDK
- Android NDK (`28.2.13676358`, Android Studio recommended)
- Java 17 toolchain
- Protobuf compiler of a compatible version (`protoc`, version `30.2` seems to work)
- Rust toolchain (`rustup` recommended)

To install the rust toolchain for all build targets, perform the following:
```
$ TOOLCHAIN=$(grep channel domain/libthreema/rust-toolchain.toml | cut -d'"' -f2)
$ rustup target add --toolchain $TOOLCHAIN armv7-linux-androideabi aarch64-linux-android i686-linux-android x86_64-linux-android
# You may need to add the cargo component manually
$ rustup component add cargo --toolchain $(rustup toolchain list | grep $TOOLCHAIN)
```

In order to build a universal APK, the following command should suffice:
```
./gradlew assemble<variant> -PbuildUniversalApk -PnoAbiSplit
```
where `variant` could be, for example, `Store_threemaDebug` (requires Play Services) or `LibreDebug`
for Threema Store-licensed builds.

## Recommendation

We would recommend just using the `LibreDebug` variant with a Threema Store license.
To build this variant as a release APK in a reproducible way requiring only Docker
and a basic Bash shell environment, run the following from this directory:

```sh
threema-android/build.sh
```

This will run Threema's build container and produce a signed universal APK at
`threema-android/release/6.3.0-1113/libre_private/app-libre-universal-release.apk`
with a generated keystore. This APK file can be installed on the attacker's device.
Make sure to remove the Docker image and build caches after building the APK to free up disk space.

In the event that any bug has been fixed by the upstream developers, victim devices
with the official build `6.3.0-1113` installed could be used to reproduce the issues.
