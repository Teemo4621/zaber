import assert from "node:assert/strict";
import { test } from "node:test";
import { dayKey, firstDay, occurrences } from "./repeat.ts";

const at = (...a) => new Date(...a).getTime();
const make = (start, end, more = {}) => ({ startMs: start, endMs: end, allDay: false, ...more });
const days = (a, from, to) => occurrences(a, from, to).map((o) => dayKey(new Date(o.startMs)));

test("single events and events saved before repeats existed", () => {
  const a = make(at(2026, 11, 28, 9), at(2026, 11, 28, 10));
  assert.deepEqual(days(a, at(2026, 11, 28), at(2026, 11, 29)), ["2026-12-28"]);
  assert.deepEqual(days(a, at(2026, 11, 28, 10), at(2026, 11, 29)), []);
});

test("daily and weekdays cross the year, never before the first day", () => {
  const span = [at(2026, 11, 28), at(2027, 0, 5)];
  const a = make(at(2026, 11, 30, 9), at(2026, 11, 30, 10));
  assert.deepEqual(days({ ...a, repeat: "daily" }, ...span), ["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02", "2027-01-03", "2027-01-04"]);
  assert.deepEqual(days({ ...a, repeat: "weekdays" }, ...span), ["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-04"]);
  assert.equal(dayKey(firstDay(new Date(2027, 0, 2), "weekdays")), "2027-01-04");
});

test("weekly keeps its time; skipped days stay out", () => {
  const a = make(at(2026, 11, 28, 9, 30), at(2026, 11, 28, 10), { repeat: "weekly", skip: ["2027-01-04"] });
  assert.deepEqual(occurrences(a, at(2027, 0, 1), at(2027, 0, 12)), [{ startMs: at(2027, 0, 11, 9, 30), endMs: at(2027, 0, 11, 10) }]);
});

test("monthly on the 31st skips short months", () => {
  const a = make(at(2026, 11, 31, 9), at(2026, 11, 31, 10), { repeat: "monthly" });
  assert.deepEqual(days(a, at(2027, 0, 1), at(2027, 4, 1)), ["2027-01-31", "2027-03-31"]);
});

test("an event past midnight shows on both days; all-day ends at midnight", () => {
  const a = make(at(2026, 11, 28, 23), at(2026, 11, 29, 1), { repeat: "daily" });
  assert.deepEqual(days(a, at(2026, 11, 30), at(2026, 11, 31)), ["2026-12-29", "2026-12-30"]);
  const all = make(at(2026, 11, 28), at(2026, 11, 29), { repeat: "daily", allDay: true });
  assert.deepEqual(days(all, at(2026, 11, 30), at(2026, 11, 31)), ["2026-12-30"]);
});
