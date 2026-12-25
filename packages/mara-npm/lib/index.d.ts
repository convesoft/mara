// The types of the Node library: a client of one project, whose operations are typed in
// `operations.d.ts`.

import type { Client as ClientInterface } from "./operations.js";

export type * from "./operations.js";
export { MaraError } from "./operations.js";

export interface ClientOptions {
  /** The project root, relative to the working directory when the client is created. */
  project?: string;
  /** Run every call in this process, neither reaching a daemon nor starting one. */
  noDaemon?: boolean;
}

export declare class Client implements ClientInterface {
  constructor(options?: ClientOptions);
  run: ClientInterface["run"];
}

/**
 * A client of the project `options.project`, or of the one found from the working directory of
 * each call upward.
 */
export declare function createClient(options?: ClientOptions): Client;
