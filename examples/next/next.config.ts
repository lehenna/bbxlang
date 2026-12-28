import { withBbx } from "@bbxlang/react/next";
import type { NextConfig } from "next";

const config: NextConfig = {
  agentRules: false,
  // The packages are linked from ../../packages. An app that installs them does not need this.
  turbopack: { root: new URL("../..", import.meta.url).pathname.replace(/^\/(?=[A-Za-z]:)/, "") },
};

export default withBbx(config);
