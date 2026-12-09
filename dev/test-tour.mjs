// The tour that the "KI-Vorführung" button plays runs through: a world, a
// building, an upgrade, out to the Aschenkrone, the mothership's close-up. DEV ONLY.
//   node dev/test-tour.mjs
import { openStudy } from './run.mjs';

const s = await openStudy();
let failed = 0;
const check = (ok, text) => {
  console.log((ok ? 'ok   ' : 'FAIL ') + text);
  if (!ok) failed++;
};
const r = await s.exec('demo', { name: 'tour', fast: true });
check(r.steps === r.of, `every step was reached (${r.steps} of ${r.of})`);
const did = (rx) => r.log.some((l) => l.ok && rx.test(l.brief || ''));
check(did(/"selection":\{"t":"planet","id":"planet:1:27:4"\}/), 'the home world was selected by a click');
check(did(/"id":"field:\d+","clicked":true/), 'a field of the surface was clicked');
check(did(/adamantbohrung/), 'a building was chosen from the ring menu');
check(did(/"id":"button:bauen","clicked":true/), 'the building was confirmed');
check(did(/"id":"button:(ausbauen|in-die-h)/), 'an upgrade was started');
check(did(/"selection":\{"t":"msh","id":"mothership:m1"\}/), 'the mothership at the Aschenkrone was selected');
const st = await s.exec('state');
check(st.closeUp && st.closeUp.t === 'msh', 'the tour ends in the close-up of the mothership');
r.log.filter((l) => !l.ok).forEach((l) => console.log('     (optional step skipped: ' + l.op + ', ' + l.error + ')'));
check(s.errors.length === 0, 'no page errors ' + s.errors.join('; '));
await s.close();
process.exit(failed ? 1 : 0);
