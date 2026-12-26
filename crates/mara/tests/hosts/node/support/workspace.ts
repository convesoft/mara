// A browser workspace of a test's page beside a copy of the same fixture in CLI direct mode, so
// that each request compares the two: the copy receives the same requests and the same writes of
// the caller, and its files are the expected bytes.

import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import {
  type Answer,
  type Arguments,
  type Change,
  type Files,
  type Json,
  type Page,
  applied,
  changeSet,
  cli,
  copy,
  encode,
  filesOf,
  fixture,
  pairMids,
  removeFile,
  replaceMids,
  withoutGeneratedRevisions,
} from "./hosts.ts";

export class Compared {
  readonly page: Page;
  readonly supplied: ReturnType<typeof fixture>;
  readonly root: string;

  /** A workspace of the fixture `name`'s files but `.git` on `page`, and its CLI copy. */
  static async create(page: Page, name: string) {
    const supplied = fixture(name);
    const created = await page.harness("create", encode(supplied.files));
    assert.deepEqual(created, {}, `the workspace of ${name} was not created`);
    return new Compared(page, supplied, copy(supplied.root));
  }

  constructor(page: Page, supplied: ReturnType<typeof fixture>, root: string) {
    this.page = page;
    this.supplied = supplied;
    this.root = root;
  }

  /** The workspace's call `name` with `args`: `{ result }`, or `{ error }` with its reply. */
  browser(name: string, args: Arguments = {}, options?: Json): Promise<Answer> {
    return this.page.harness("run", name, args, options);
  }

  /** The change set of the workspace. */
  async export(): Promise<Change[]> {
    const exported = await this.page.harness("export");
    assert.equal(exported.error, undefined, JSON.stringify(exported.error));
    return exported.changes;
  }

  /** The files of the workspace: the supplied files with its change set applied. */
  async files(): Promise<Files> {
    return applied(this.supplied.files, await this.export());
  }

  /** The copy's files but `.git`. */
  expectedFiles() {
    return filesOf(this.root);
  }

  /** The change set that the copy's writes made. */
  expectedChanges() {
    return changeSet(this.supplied.files, this.expectedFiles(), this.supplied.hashes);
  }

  /**
   * Runs `name` with `args` in the workspace and in CLI direct mode on the copy, and checks
   * that both succeed or, where `error` names a code, that both fail with it. The workspace must
   * give the copy's result, or failure, once the MIDs it generated are paired with the copy's,
   * and `normalize`, given each and whether it is the workspace's, made them alike. Returns the
   * copy's printed object.
   */
  async request(
    name: string,
    args: Arguments = {},
    {
      error,
      normalize = (value) => value,
    }: { error?: string; normalize?: (value: Json, browser: boolean) => Json } = {},
  ): Promise<Json> {
    const ours = await this.browser(name, args);
    const theirs = cli(this.root, name, args);
    const pairs = pairMids(this.supplied.files, this.expectedFiles(), await this.files());
    const mids = new Set(pairs.values());
    const shown = `${name} ${JSON.stringify(args)}`;
    const expected = [error !== undefined, error];
    const must = error === undefined ? "must succeed" : `must fail with ${error}`;
    const ending = (failure: Json) => [failure !== undefined, failure?.code];
    assert.deepEqual(ending(theirs.json.error), expected, `${shown} ${must} in direct mode: ${JSON.stringify(theirs)}`);
    assert.deepEqual(ending(ours.error), expected, `${shown} ${must} in the workspace: ${JSON.stringify(ours)}`);
    const printed = error === undefined ? ours.result : ours.error.reply;
    assert.ok(printed, `${name}: the workspace gave no reply: ${JSON.stringify(ours)}`);
    const paired = JSON.parse(replaceMids(JSON.stringify(printed), pairs));
    assert.deepEqual(
      normalize(withoutGeneratedRevisions(paired, mids), true),
      normalize(withoutGeneratedRevisions(theirs.json, mids), false),
      shown,
    );
    return theirs.json;
  }

  /** Gives the file at `path` the bytes `contents` in the workspace and in the copy. */
  async write(path: string, contents: string | Buffer) {
    const bytes = Buffer.from(contents as string);
    assert.deepEqual(await this.page.harness("write", path, bytes.toString("base64")), {});
    mkdirSync(dirname(join(this.root, path)), { recursive: true });
    writeFileSync(join(this.root, path), bytes);
  }

  /**
   * Removes the file at `path` in the workspace and in the copy, with each directory above it in
   * the copy that it leaves empty, as the workspace's memory does.
   */
  async remove(path: string) {
    assert.deepEqual(await this.page.harness("remove", path), {});
    removeFile(this.root, path);
  }

  /** Checks that the workspace's files are the copy's, once their generated MIDs are paired. */
  async sameFiles() {
    const expected = this.expectedFiles();
    const files = await this.files();
    const pairs = pairMids(this.supplied.files, expected, files);
    const paired = new Map([...files].map(([path, bytes]) => [path, replaceMids(bytes.toString("utf8"), pairs)]));
    assert.deepEqual(paired, new Map([...expected].map(([path, bytes]) => [path, bytes.toString("utf8")])));
  }
}
