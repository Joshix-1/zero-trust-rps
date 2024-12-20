#!/bin/sh
export "ANDROID_NDK_ROOT=$(echo ~/Android/Sdk/ndk/*)"
export CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG=true
exec cargo ndk -t aarch64-linux-android build "$@"
