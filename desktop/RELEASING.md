# Releasing the desktop client

Run these in order. Each one has caught a real failure at least once; none of them is
here for symmetry.

## Before the tag

1. **Bump with the script, never by hand.**
   `desktop/scripts/bump-version.sh X.Y.Z`
   It moves the version in `desktop/Cargo.toml` and `desktop/Cargo.lock` together and then
   runs `cargo metadata --locked`, which fails when the two disagree. 0.1.49 was tagged
   with the lock one version behind and the packages build died at `cargo build --release
   --locked`; the same check, run before the tag, takes a second.

2. **Brace count on every edited `.slint`.** `{` and `}` must be equal before the commit.
   0.1.48 shipped a syntax error because a script removed a closing brace along with the
   block it was deleting, and both CI jobs found it instead of the commit.

3. **After any script edits a file, run the one cheap command that owns it** and read the
   exit code - not the whole build, just the parse or check for that file. Then commit.

   **And for a visual change, capture the frame before the tag.** Not a frame of the
   previous release, not a frame of the build you meant to ship: the running binary, at the
   size the change is about. 0.1.52 shipped `horizontal-stretch: 0` on the share password
   badge because the same property fixes the same shape on the Devices page, and the badge
   did not move - the property was on the wrong element. One capture would have caught it
   before the tag instead of after the publish.

4. **Green CI on the branch head**, every job, before merging.

## Tagging

5. `git fetch origin main`, merge with `--no-ff`, push, then **wait for green on the merge
   commit** - three workflows run on `main` (desktop, container, guard).
6. Prove the tag will point at what is published: `git rev-parse HEAD` must equal
   `git rev-parse origin/main`.
7. Create the tag in its own command. **Never move or delete a tag, even a wrong one** -
   supersede it with the next patch version.

## After packages publishes

8. Download every asset with `Accept: application/octet-stream` (the plain URL returns a
   JSON stub), then in order: `sha256sum -c SHA256SUMS`, `./kfiles-desktop --version`, and
   an unknown flag such as `--frobnicate` **unpiped**, checking for exit 2. A pipe hands
   you the exit code of `tail`, not of the binary.
9. Frames come from the published binary, and by **window capture**: `xwd -id <window>`
   then `python3 /tmp/wcap.py <xwd> <png>`. Root capture (`xwd -root` through `xwdtopnm`)
   breaks on a resized window and turns it into diagonal stripes that look exactly like a
   rendering bug. If a capture and the app disagree, the capture is the suspect until the
   window's own pixels say otherwise.
10. PATCH the release body, then read the public page back.

## Afterwards

11. Delete `/tmp/ghcred.sh` and the token file the vault wrote
    (`/home/sandbox/.vault/github-token-koko-*/password`).
