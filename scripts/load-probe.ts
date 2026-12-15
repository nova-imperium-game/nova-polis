// A probe of the runner's speed for the load run (scripts/load.ts): it does
// the same fixed work every 100 ms and prints the CPU time and wall time each
// chunk took, one JSON line per chunk. The CPU time of fixed work grows when
// the machine under the runner is slowed (a busy neighbour, throttling), but
// not when the processes of the run only take turns on the cores.
const WORK = 2_000_000;
const PAUSE_MS = 100;
let state = 0x9e3779b9;
function chunk(): number {
  for (let index = 0; index < WORK; index++) {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
  }
  return state;
}
let sink = 0;
setInterval(() => {
  const wall = process.hrtime.bigint();
  const cpu = process.cpuUsage();
  sink ^= chunk();
  const used = process.cpuUsage(cpu);
  const took = Number(process.hrtime.bigint() - wall) / 1000;
  process.stdout.write(
    `${JSON.stringify({ t: Date.now(), cpu: used.user + used.system, wall: Math.round(took), sink: sink & 1 })}\n`,
  );
}, PAUSE_MS);
// Experiment: the latency of a synced write on the runner's disk.
import { openSync, writeSync, fdatasyncSync } from 'node:fs';
const fd = openSync(`${process.env.RUNNER_TEMP ?? '/tmp'}/probe-sync.bin`, 'w');
const page = Buffer.alloc(8192, 7);
setInterval(() => {
  const begun = process.hrtime.bigint();
  writeSync(fd, page, 0, page.length, 0);
  fdatasyncSync(fd);
  process.stdout.write(`${JSON.stringify({ t: Date.now(), sync: Number(process.hrtime.bigint() - begun) / 1000 })}\n`);
}, 50);
