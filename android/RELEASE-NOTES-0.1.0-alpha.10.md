# KFiles 0.1.0-alpha.10 (Android, debug)

What changed since alpha.9.

## Camera backup

A photo is skipped only when the server already holds those exact bytes. The
worker compares content, not the file's name and not a date, so two photos that
share a name are both backed up, and photos an older build passed over are picked
up on the next run without you doing anything. The Backups screen now says how
many were uploaded, how many failed and how many were already there, and one
sentence explains what "already backed up" means.

The two switches are real: Wi-Fi only makes the job run only on an unmetered
network, charging only makes it wait for the charger, and changing either one
changes the job that is already queued rather than waiting for the next install.

## Files and shares

Search in the top folder works. It used to take you to a filtered-looking URL and
then show the same unfiltered list. A share link now shows its expiry and its
download count on a phone, where those two columns used to be hidden with nothing
in their place.

## Numbers that were not the thing they claimed

"On disk" now counts the bytes the trash is holding, and says so: those bytes
stay on disk until the retention clears them, so a figure labelled on disk that
left them out could not be reconciled with the disk.

"Refresh devices" on the Connect screen now says what it found, or why it could
not check, instead of tapping into silence.

## Performance

Measured with `bun run bench` on a 1 vCPU sandbox, and stated as measured:

- RSS growth during a 1 GB upload: 18.6 MB peak 60.1 at 945 MB/s (budget under 80) — pass
- dedup: 8 MB saved on the second copy — pass
- resumable upload: resumes by resending only the chunks the server reports missing — pass
- 1 GB download: 1024 MB back, 200 — pass
- idle memory: 41.5 MB median over ten boots, against a 40 MB budget — **miss**

The idle memory miss is about 1.5 MB. Loading the route modules on first use
instead of at boot moved the median 0.2 MB, which is inside the noise, and the
Bun runtime plus SQLite floor is 28.4 MB of the 41.5. Getting under 40 would mean
dropping a feature or changing the runtime, not tuning this one.

## Install

The APK is attached to this release. It is a debug build, signed with the Android
debug key: fine for sideloading, not for the Play Store. It installs over an
earlier alpha.
