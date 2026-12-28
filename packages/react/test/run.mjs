// Every test, in the newest and in the oldest React that the package supports.
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const cwd = fileURLToPath(new URL("..", import.meta.url));
const runs = ["19", "18"].map(
  (version) =>
    new Promise((done) => {
      const args = ["--import", "./test/setup.mjs", "--test", "test/*.test.mjs"];
      spawn(process.execPath, args, { cwd, stdio: "inherit", env: { ...process.env, REACT: version } }).on("exit", (code) => done(code ?? 1));
    }),
);
process.exitCode = (await Promise.all(runs)).some(Boolean) ? 1 : 0;
