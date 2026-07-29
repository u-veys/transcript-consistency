#!/usr/bin/env bash
cd "$(dirname "${BASH_SOURCE[0]}")"
./scripts/build-release.sh -v libre_private -k release/keystore -b --no-image-export --i-accept-the-android-sdk-license
