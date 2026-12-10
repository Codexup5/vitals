# The local API

A read-only HTTP API of the panel for programs on the same PC. The first one is the tablet companion agent: it reads the
vitals here and shows them on a tablet. Nothing in it is sent out of the PC, and nothing in it changes the PC.

The contract (the port, the three paths, the event name and the shapes) lives in `crates/vitals-ipc`, in `local_api` and
the `Api*` types, so the panel and the agent share one definition. The listener is `src-tauri/src/local_api`.

## Where it listens

- `127.0.0.1:8087` only, the loopback of this PC. It is `vitals_ipc::local_api::PORT`, a constant, not a setting:
  8085 is `LibreHardwareMonitor`, 8086 and 8088 are InfluxDB's.
- It starts with the panel window (`start_panel`). `vitals.exe --mcp`, `--status` and `--elevated` open no socket.
- If the port is taken, the panel logs `the local API did not start: ...` and goes on without the API.

## The routes

Every route is `GET`. The JSON is camelCase, the shapes are the `vitals-ipc` types of the same name. Optional values the
PC does not report are `null`. The examples are cut short.

### `GET /api/v1/health`

Liveness and the version of the panel: an `ApiHealth`.

```json
{ "status": "ok", "version": "0.1.0" }
```

### `GET /api/v1/snapshot`

The sensors at this moment and the fixed drives: an `ApiSnapshot`. `sensors` is a `SensorsLive` (the latest reading and
the points of the last ten minutes, oldest first), `volumes` are `Volume`s. The physical disks are not in it: reading
them opens a WMI connection per call.

```json
{
  "version": "0.1.0",
  "sensors": {
    "reading": {
      "time": 1796700000,
      "cpu": { "name": "AMD Ryzen 7", "loadPct": 12.5, "mhz": 4200.0, "baseMhz": 3800.0, "tempC": 51.0, "powerW": 48.2 },
      "ramUsedBytes": 17179869184,
      "ramTotalBytes": 34359738368,
      "gpus": [{ "name": "NVIDIA GeForce RTX", "tempC": 44.0, "loadPct": 3.0, "powerW": 22.0, "vramUsedMb": 1500.0 }],
      "fans": [{ "name": "Fan #1", "rpm": 820.0 }],
      "hasLhm": true
    },
    "points": [{ "time": 1796699998, "cpuLoadPct": 11.0, "ramUsedPct": 50.0, "gpuTempC": 44.0, "cpuTempC": 51.0 }]
  },
  "volumes": [{ "letter": "C", "label": "System", "totalBytes": 1000204886016, "freeBytes": 412316860416 }]
}
```

A snapshot counts as an ask for the live sensors (see "The sampler"), so a program that only polls it gets fresh
readings. The first answer after a quiet time waits for the first reading, a few seconds at most.

### `GET /api/v1/live`

A Server-Sent Events stream. A frame comes at once and then every two seconds, until the client closes the connection.
The `event:` is `live` (`vitals_ipc::local_api::LIVE_EVENT`), the `data:` is one line with a `SensorsLive` as the window
gets it, its ten minutes of points included: tens of KB a frame. The answer is `text/event-stream` with no length; its
body ends when the connection does.

```text
event: live
data: {"reading":{"time":1796700000,"cpu":{...},...},"points":[...]}

```

Try it (`curl.exe`, not the PowerShell alias; `-N` turns off the buffering):

```text
curl.exe -N http://127.0.0.1:8087/api/v1/live
curl.exe http://127.0.0.1:8087/api/v1/health
```

## What it refuses

A refusal has no body. Every answer, a refusal too, carries `Connection: close` and `Cache-Control: no-store`.

| Status | When                                                                                          |
| ------ | --------------------------------------------------------------------------------------------- |
| 400    | not HTTP/1.0 or 1.1, no `Host` or two of them, a head over 8 KiB, or a head not whole in 5 s |
| 403    | `Host` is not `127.0.0.1:8087` or `localhost:8087` (ASCII case-insensitive, the port is own)  |
| 404    | a path that is not one of the three (a query string is ignored; a trailing `/` is not)        |
| 405    | a method other than `GET`; the answer says `Allow: GET`                                       |
| 503    | eight clients are served already                                                              |

The `Host` check comes before the method and the path. It keeps a web page in a browser from reaching the API through
DNS rebinding: the page's `Host` is its own name. There is no CORS header, so a page cannot read an answer either.

## The sampler

The live sensors (the counters and `nvidia-smi`, every two seconds) are read only while somebody wants them. The sampler
runs while there is a subscriber, or the last ask is younger than 15 seconds, and stops under the same lock when neither
holds.

- A subscriber is an open `/api/v1/live` stream. It is counted for as long as the connection lives, so the sampler runs
  for it without a pause and stops some time after the last stream is gone.
- An ask is the window's poll (every two seconds, a lease of 15 seconds, because the window cannot announce its close)
  or a `/api/v1/snapshot` request.
- With no window, no stream and no snapshot, only the five-minute history sample runs.

The log says `the live sensors started` and `the live sensors stopped` at info, so the end of a lease is visible.

## What it never does

- It does not listen on any address but `127.0.0.1`.
- It does not change anything: no method but `GET`, no route that writes, deletes or starts a program.
- It sends nothing out of the PC and has no login: the loopback is the only boundary, and `Host` is checked.
- It does not serve more than eight clients at once, nor wait on a slow one: reads and writes time out after 5 seconds.
- It is not a Tauri command: `capabilities/default.json` does not know it.

The listener is a server of a kind the canon's "No back end" does not foresee; the row for it is in
`docs/deviations.md`.
