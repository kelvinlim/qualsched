/**
 * Regression: the survey-profile selection effect must not subscribe to the
 * message-preview generation it increments.
 *
 * `previewOp += 1` reads and writes the same state. Inside the effect that
 * runs when the selected profile changes, that subscription looped until
 * Svelte threw effect_update_depth_exceeded, and clicks on the profile list
 * stopped updating the selection (web and desktop share this screen).
 *
 * Invoked with `node --experimental-strip-types lib/project-screen-effect.test.ts`.
 */
import { readFileSync } from "node:fs";
import { compile } from "svelte/compiler";

const source = readFileSync(
  new URL("../screens/ProjectScreen.svelte", import.meta.url),
  "utf8",
);
const { js } = compile(source, {
  filename: "ProjectScreen.svelte",
  generate: "client",
});

const start = js.code.indexOf("$.user_effect(");
const end = js.code.indexOf("function slotsProblem");
if (start < 0 || end < start) {
  throw new Error("could not find the survey-profile selection effect");
}
const effect = js.code.slice(start, end);
const readAt = effect.indexOf("$.get(previewOp)");
const untrackAt = effect.lastIndexOf("untrack(", readAt);
if (readAt < 0) {
  throw new Error("selection effect no longer bumps previewOp");
}
if (untrackAt < 0) {
  throw new Error(
    "previewOp is read inside the selection effect outside untrack; that loops and profile clicks stop applying",
  );
}

console.log("project screen effect: preview bump is untracked");
