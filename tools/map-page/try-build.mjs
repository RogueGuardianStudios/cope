// Tries the map page's build, and keeps nothing of it.
//
//   node tools/map-page/try-build.mjs <map folder>
//
// It makes a folder of its own under the system's temp folder, runs build.mjs beside this file with the same Node on
// that map, with the page written in that folder, prints what the build printed, removes the folder, and ends with the
// code the build ended with. So the build can be run as a check that writes nothing in the repository.
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const mapDir = process.argv[2];
if (!mapDir || process.argv.length > 3) {
  console.error("usage: node try-build.mjs <map folder>");
  process.exit(2);
}

const build = join(dirname(fileURLToPath(import.meta.url)), "build.mjs");
const own = mkdtempSync(join(tmpdir(), "cope-map-page-"));
let code = 1;
try {
  // The build's output goes straight to where this program's own goes, so it is printed as the build printed it.
  const done = spawnSync(process.execPath, [build, mapDir, join(own, "map.html")], { stdio: "inherit" });
  if (done.error) console.error(`try-build.mjs: the build could not be run: ${done.error.message}`);
  else if (done.status === null) console.error(`try-build.mjs: the build was stopped by ${done.signal}`);
  else code = done.status;
} finally {
  rmSync(own, { recursive: true, force: true });
}
process.exit(code);
