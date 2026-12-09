/**
 * Unit tests for Hide PHI formatting and persistence.
 * Run with `node --experimental-strip-types lib/phi.test.ts`.
 */
import {
  HIDE_PHI_KEY,
  PHI_MASK,
  isPhiCoreField,
  maskPhiCell,
  maskPhiText,
  participantLabel,
  readHidePhi,
  subjectCodeUnderName,
  writeHidePhi,
} from "./phi.ts";

function assertEqual(got: unknown, expected: unknown, label: string) {
  const g = JSON.stringify(got);
  const e = JSON.stringify(expected);
  if (g !== e) throw new Error(`${label}: got ${g}, expected ${e}`);
}

// Defaults to false when unset or unavailable.
assertEqual(readHidePhi(null), false, "no storage defaults false");
const mem = new Map<string, string>();
const store = {
  getItem: (k: string) => mem.get(k) ?? null,
  setItem: (k: string, v: string) => {
    mem.set(k, v);
  },
};
assertEqual(readHidePhi(store), false, "empty storage defaults false");

writeHidePhi(true, store);
assertEqual(mem.get(HIDE_PHI_KEY), "1", "persists enabled flag");
assertEqual(readHidePhi(store), true, "reads enabled flag");

writeHidePhi(false, store);
assertEqual(mem.get(HIDE_PHI_KEY), "0", "persists disabled flag");
assertEqual(readHidePhi(store), false, "reads disabled flag");

const throwingStore = {
  getItem: () => {
    throw new Error("blocked");
  },
  setItem: () => {
    throw new Error("blocked");
  },
};
assertEqual(readHidePhi(throwingStore), false, "throwing getItem falls back to false");
writeHidePhi(true, throwingStore);

// Participant label resolution.
assertEqual(
  participantLabel(false, "Ada Lovelace", "su-1361", "CID_ada"),
  "Ada Lovelace",
  "unhidden prefers real name",
);
assertEqual(
  participantLabel(false, "", "su-1361", "CID_ada"),
  "CID_ada",
  "unhidden falls back to id when name is empty",
);
assertEqual(
  participantLabel(true, "Ada Lovelace", "su-1361", "CID_ada"),
  "su-1361",
  "hidden prefers extRef over contactId",
);
assertEqual(
  participantLabel(true, "Ada Lovelace", "   ", "CID_ada"),
  "CID_ada",
  "hidden falls back to contactId when extRef is blank",
);
assertEqual(
  participantLabel(true, "Ada Lovelace", "", ""),
  "(hidden)",
  "hidden never leaks realName when both extRef and id are absent",
);

// Subject code under the name, only while PHI is visible.
assertEqual(
  subjectCodeUnderName(false, "P-1001"),
  "P-1001",
  "visible name column shows the subject code underneath",
);
assertEqual(
  subjectCodeUnderName(false, "  P-1001  "),
  "P-1001",
  "subject code is trimmed",
);
assertEqual(subjectCodeUnderName(false, ""), null, "blank subject code is omitted");
assertEqual(subjectCodeUnderName(false, "   "), null, "whitespace subject code is omitted");
assertEqual(subjectCodeUnderName(false, null), null, "missing subject code is omitted");
assertEqual(
  subjectCodeUnderName(true, "P-1001"),
  null,
  "hidden name column does not add a second line",
);

// Masking direct PHI values.
assertEqual(maskPhiText(false, "+16125551234"), "+16125551234", "unhidden phone");
assertEqual(maskPhiText(true, "+16125551234"), PHI_MASK, "hidden phone masked");
assertEqual(maskPhiText(true, ""), "—", "hidden empty stays em-dash");
assertEqual(maskPhiCell(true, "ada@example.org"), PHI_MASK, "hidden cell masked uniformly");
assertEqual(maskPhiCell(true, "   "), null, "hidden blank cell is null");
assertEqual(maskPhiCell(false, "ada@example.org"), "ada@example.org", "unhidden cell kept");

// Masking top-bar account, study/profile name, and sidebar signed-in user email.
assertEqual(maskPhiText(true, "kolim-umn"), PHI_MASK, "hidden account name masked");
assertEqual(maskPhiText(false, "kolim-umn"), "kolim-umn", "unhidden account name kept");
assertEqual(
  maskPhiText(true, "R34 EMA Spinal Cord Injury"),
  PHI_MASK,
  "hidden study/profile name masked",
);
assertEqual(
  maskPhiText(true, "lim.kelvino@gmail.com", ""),
  PHI_MASK,
  "hidden signed-in user email masked",
);
assertEqual(maskPhiText(true, "", ""), "", "empty hidden user email stays empty");

// Core field classification.
assertEqual(isPhiCoreField("firstName"), true, "firstName is PHI");
assertEqual(isPhiCoreField("lastName"), true, "lastName is PHI");
assertEqual(isPhiCoreField("email"), true, "email is PHI");
assertEqual(isPhiCoreField("phone"), true, "phone is PHI");
assertEqual(isPhiCoreField("extRef"), false, "extRef is not masked");

console.log("phi tests ok");
