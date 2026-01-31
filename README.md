# trellofs

The Trello POSIX Filesystem, powered by FUSE, that everyone always knew they
did not want or need.

## The Main Questions

### Why?

Because I wanted to learn Go. And what better way to do it if not by doing
something fun?

**update 2026-01-31:** And then refresh my knowledge or Rust. Hence `v2/`.

### Does it work?

#### Go version (`v1/`)

To some extent, yes. At time of writing, the filesystem is read-only. One is
able to obtain information all the way to the card level. Cards are represented
as directories, and their fields are presented to the user as files. Not all
fields are handled though, including comments and attachments.

#### Rust version (`v2/`)

As of 2026-01-31, the rust FUSE filesystem runs in read-only mode. The
objective is to make it a fully functional filesystem I can use in my
day-to-day, but it might take a minute or two to get there.

### Will it be further developed?

The Go version in `v1/`, very unlikely. I'm not the biggest fan of Go in
general, and I had my fun with it at the time of its development. Besides, the
focus is now on `v2/`.

The Rust version in `v2/` will see some further development in the short-term.
I intend to include this in my day-to-day workflow, and, until I realize how
ridiculous that actually is, I'll be devoting some time to it.

## Running

### Go (`v1/`)

Admitedly I have little experience with Go projects, so my understanding on how
to run this code is poor. As I understand, it should be a matter of running
`go build -o trellofs <args>` on this repository's `src` directory.
Alternatively, `go run trellofs <args>` on the same directory.

The program will require two arguments: `--mount /path/to/dir` and
`--config /path/to/config.json`. The former is the mount point for the
filesystem; the latter the configuration providing credentials to access
Trello's API.

Once the filesystem is mounted, it should just be a matter of using the
specified mountpoint as any other filesystem.

### Rust (`v2/`)

Build with `cargo build --release` in the `v2/` directory. The binary will be
at `v2/target/release/trellofs`.

Run with `trellofs --mount /path/to/dir --config /path/to/config.yaml`. The
mount point must exist and be empty. The config file should be based on
`v2/config-sample.yaml` with your Trello API credentials.

## Obtaining Credentials & Configuration

Given my purpose was not to figure out how to have a CLI application being able
to authenticate over OAuth 2.0, I went with the easy way: grab an API key and
an API token from Trello's developer tools. That worked fine for the purposes
of this project.

Obtaining these tokens is achieved by heading over to
[Trello](https://trello.com/app-key) and following their instructions.

Sample configuration files exist in this repository, in their corresponding
versions. Populate the sample configuration file with the appropriate values,
and it _should_ work.

## Contributing

Given how unlikely it is for anyone to ever contribute to this project, we'll
keep contribution guidelines pretty lax. We do however require

- a [DCO](https://developercertificate.org/), by signing off the work with a
  `Signed-Off-By: My Name <me@foo.bar>` line on the work's commits
- having GPG signed, and github-verified, commits
- observing the general contribution guidelines in
  [`CONTRIBUTING`](./CONTRIBUTING.md)

The only thing we ask is: do not submit anything to `v1/`. Changes to the Go
version will be ignored. Not because we hate you, but because we kinda,
slightly, really dislike Go.

## LICENSE

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version.

See the LICENSE file for more information.
