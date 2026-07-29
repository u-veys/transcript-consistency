<!-- Copyright 2014 Signal Messenger, LLC -->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Signal Desktop Modifications

This is an experimental client forked from Signal Desktop.

Note that this client removes redactions usually present in logs to support development,
so exercise caution when using it.

## Usage

The UI for exclusions and overrides is accessible with the "\+" button of the
composition area of a conversation.

## Building

A Docker container is provided based on [`x11vnc-desktop`](https://github.com/x11vnc/x11vnc-desktop) which includes all dependencies
required for development builds. This requires `python3` and `docker` on the host and should work on most Linux hosts.
Use `build-container.py` to build the image and `start-container.py` to start it. Note that the Dockerfile will copy this project
to the container's image when building the image (i.e., when you run the first script), which will be in `~/signal-desktop`
inside the container. If you restart the container, changes inside of that directory would be lost. Alternatively,
the `--dev` flag of `start-container.py` will use `~/signal-desktop-dev` as the default working directory, which is a
bind mount of your host's repository, so changes will persist.

To actually build and run the application (inside the container) with all dependencies installed, use the `justfile`:
```
$ just run
```
This will first run all compilation steps and then start the application. This command should be used after switching branches, for example.
Note, however, that if you switched branches on your host, `~/signal-desktop` inside the container would only reflect that change
if the container is rebuilt (unlike `~/signal-desktop-dev`). Switching the branch inside the container would thus be recommended to avoid
confusion.

To simply start the application without recompiling, use the following target:
```
$ just start
```

If you want to include a custom pinned certificate in the build (e.g. for Burp), you can use the `install-proxy-cert` `justfile` target:
```
$ just install-proxy-cert <curl_compatible_url>
```

To build an AppImage (release version) of the application *on your host* with the `reproducible-builds/` Docker image,
a `build-appimage` `justfile` target is provided:
```
$ just build-appimage
```
Note that this command would require `just` to be installed on your host. Alternatively, use
`(cd reproducible-builds; BUILD_TARGETS=appimage ./build.sh public)` to run the underlying build command.
The resulting AppImage will be found in `release/Signal-<version>.AppImage`

### Cleanup

Since the container image can get quite large, make sure to `docker image rm <image>` the image if it is not required anymore.
Additionally, the container config uses a Docker volume, so make sure to remove that as well (`docker volume rm <volume>`) after testing.
It may also be advisable to prune the build cache (`docker buildx prune`) to remove unneeded data.

## Running The Application

For development builds, using `just start` is sufficient. Note that this will use `~/.config/Signal-development` as a config directory.
The AppImage should be used for release builds and will use `~/.config/Signal` as a config directory.
If you want to use multiple instances, create a `local-<profile>.json` config file in the `config` subdirectory (using `development.json` as a base
and renaming the `storageProfile` to `<profile>`) and
export the `NODE_APP_INSTANCE=<profile>` environment variable -- this will make the application
use `~/.config/Signal-<profile>` -- but note that this does not work for the release build, where you should resort to
`XDG_CONFIG_HOME=<config_dir>` to override the directory where the `Signal` folder will reside in (by default `~/.config`).
Do not use the AppImage on your Linux host if it would conflict with your `~/.config/Signal` data of a production version of Signal --
in this case, using a temporary `XDG_CONFIG_HOME` would be the recommended approach to not unnecessarily leak sensitive data (e.g. in logs).

# Signal Desktop

Signal Desktop links with Signal on [Android](https://github.com/signalapp/Signal-Android) or [iOS](https://github.com/signalapp/Signal-iOS) and lets you message from your Windows, macOS, and Linux computers.

[Install the production version](https://signal.org/download/) or help us out by [installing the beta version](https://support.signal.org/hc/articles/360007318471-Signal-Beta).

## Got a question?

You can find answers to a number of frequently asked questions on our [support site](https://support.signal.org/).
The [community forum](https://community.signalusers.org/) is another good place for questions.

## Found a Bug?

Please search for any [existing issues](https://github.com/signalapp/Signal-Desktop/issues) that describe your bug in order to avoid duplicate submissions.

## Have a feature request, question, comment?

Please use our community forum: https://community.signalusers.org/

## Contributing Code

Please see [CONTRIBUTING.md](https://github.com/signalapp/Signal-Desktop/blob/main/CONTRIBUTING.md)
for setup instructions and guidelines for new contributors. Don't forget to sign the [CLA](https://signal.org/cla/).

## Contributing Funds

You can donate to Signal development through the [Signal Technology Foundation](https://signal.org/donate), an independent 501c3 nonprofit.

## Cryptography Notice

This distribution includes cryptographic software. The country in which you currently reside may have restrictions on the import, possession, use, and/or re-export to another country, of encryption software.
BEFORE using any encryption software, please check your country's laws, regulations and policies concerning the import, possession, or use, and re-export of encryption software, to see if this is permitted.
See <http://www.wassenaar.org/> for more information.

The U.S. Government Department of Commerce, Bureau of Industry and Security (BIS), has classified this software as Export Commodity Control Number (ECCN) 5D002.C.1, which includes information security software using or performing cryptographic functions with asymmetric algorithms.
The form and manner of this distribution makes it eligible for export under the License Exception ENC Technology Software Unrestricted (TSU) exception (see the BIS Export Administration Regulations, Section 740.13) for both object code and source code.

## License

Copyright 2013-2024 Signal Messenger, LLC

Licensed under the GNU AGPLv3: https://www.gnu.org/licenses/agpl-3.0.html
