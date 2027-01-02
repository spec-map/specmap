# Using a specmap server

`specmap map` and `specmap plan` can keep the map on a specmap server instead of in `.specmap/map/`. The server speaks API v1, documented in the `specmap-server` repository. `specmap run` does not use a server.

## Settings

| Setting | Meaning |
|---|---|
| `--server URL` or `SPECMAP_SERVER_URL` | The server's `http://` or `https://` address. Without it, the commands work on the local map as before |
| `SPECMAP_API_KEY` | The suite's key, from `specmap-server admin create-suite NAME`. It is read from the environment only, so it never appears in a process list. A server URL without a key is a usage error |
| `--server-branch NAME` or `SPECMAP_SERVER_BRANCH` | Which branch's map the server keeps. `main` by default |

## What each command does

- **`specmap map --server URL`** runs every spec traced, as it does without a server, and then uploads the recording to `POST /v1/recordings` as a full run. The local map is saved as well. If the upload fails, the command fails with the reason and the server's map is unchanged.
- **`specmap plan --server URL`** asks `GET /v1/manifest` which files the map tracks, hashes those files and the project's other files, and sends the hashes to `POST /v1/plan`. The answer is printed the same way as a local plan. The local `.specmap/map/` is not read.

Only hashes, spec names, file paths and the map leave the machine. The config file is sent without its `env` section.

## When the server cannot answer

Before giving up, each request is tried up to four times, 0.5 s, 1 s and 2 s apart, when it cannot connect, times out, returns an unreadable body or gets a 502, 503, 504 or 520 to 530 status. Those statuses come from a proxy or tunnel in front of the server and never reached it. Any other status, such as 401 or 409, is final at once.

A `plan` that cannot reach the server, or gets a non-2xx status, a timeout or a body it cannot read, selects every spec and says why in the verdict line and in the log: `running 87 of 87 specs (the server could not answer: ...)`. A map the server does not have is a full run too, with the server's reason. This is rule 2 of [AGENTS.md](../../AGENTS.md): any doubt widens the selection.

## In CI

Run `specmap map --server URL` on the default branch after each merge, and `specmap plan --server URL` on pull requests, then pass the printed specs to plain `bundle exec rspec`. [Keeping the map up to date in CI](map_in_ci.md) describes the same split for the local map.
