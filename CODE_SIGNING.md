# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

libNIMA's Windows installers, the `-setup.exe`, the `.msi`, and `libnima.exe` in the
command's zip, are signed with that certificate from the first release after SignPath
Foundation accepted the project; the releases before it are not signed. Each is built by
GitHub Actions from the tagged source in this repository, as
[release.yml](.github/workflows/release.yml) says, and sent from there to SignPath. Every
signing is approved by hand. The macOS and Linux builds are not signed.

## Team roles

libNIMA is written and kept by one person, who has each role:

- Committers and reviewers: [Nima Askari (nimaltd)](https://github.com/nimaltd)
- Approvers: [Nima Askari (nimaltd)](https://github.com/nimaltd)

A change from anyone else comes as a pull request, and is reviewed before it is merged.

## Privacy policy

libNIMA sends nothing about you, or about what you do with it, to anyone. It connects to the
library repositories you give it, on GitHub, GitLab and the like; a GitHub token, if you
give one, goes only to GitHub.

The one exception: when it starts, it asks GitHub's API whether a newer libNIMA is out
(`https://api.github.com/repos/nimaltd/libNIMA/releases/latest`). The request carries
nothing of yours but what any web request does: your IP address, which GitHub sees, under
[GitHub's privacy
statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
Turn it off in Settings: "Look on GitHub for a new version when libNIMA starts".

The `libnima` command asks the same at most once a day while it installs a library.
`--no-update-check`, the `LIBNIMA_NO_UPDATE_CHECK` variable, and a build server, where `CI`
is set, each turn it off.
