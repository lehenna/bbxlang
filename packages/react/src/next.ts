/// <reference path="../bbx.d.ts" preserve="true" />

const LOADER = "@bbxlang/react/loader";

/** The parts of the configuration of Next.js that change here. */
interface Config {
  turbopack?: { rules?: Record<string, any> };
  webpack?: ((config: any, context: any) => any) | null;
}

/**
 * Lets a Next.js app import `.bbx` files as components, with Turbopack or webpack:
 *
 * ```ts
 * // next.config.ts
 * import { withBbx } from "@bbxlang/react/next";
 *
 * export default withBbx({});
 * ```
 */
export function withBbx<C extends object>(config: C = {} as C): C {
  const { turbopack, webpack } = config as Config;
  return {
    ...config,
    turbopack: { ...turbopack, rules: { ...turbopack?.rules, "*.bbx": { loaders: [LOADER], as: "*.js" } } },
    webpack(options: any, context: any) {
      options.module.rules.push({ test: /\.bbx$/, use: [context.defaultLoaders.babel, LOADER] });
      return webpack ? webpack(options, context) : options;
    },
  };
}
