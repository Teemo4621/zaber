import assert from "node:assert/strict";
import { test } from "node:test";
import { dayKey } from "../calendar/repeat.ts";
import { parse } from "./parse.ts";

const NOW = new Date(2026, 11, 28, 10, 0);
const read = (text) => {
  const p = parse(text, NOW);
  return [p.kind, p.title, dayKey(p.day), p.time, p.minutes, p.repeat].slice(0, p.repeat ? 6 : 5).join("|");
};
const is = (cases) => {
  for (const [text, want] of Object.entries(cases)) assert.equal(read(text), want, text);
};

test("times", () => {
  is({
    "ส่งรายงาน 16:00": "task|ส่งรายงาน|2026-12-28|16:00|60",
    "ส่งรายงาน 14.00 น.": "task|ส่งรายงาน|2026-12-28|14:00|60",
    "โทรหาแม่ 2 ทุ่ม": "task|โทรหาแม่|2026-12-28|20:00|60",
    "ประชุมบ่าย2": "task|ประชุม|2026-12-28|14:00|60",
    "ประชุม บ่าย 2 โมงครึ่ง": "task|ประชุม|2026-12-28|14:30|60",
    "กินข้าว เที่ยง": "task|กินข้าว|2026-12-28|12:00|60",
    "วิ่ง 5 โมงเย็น": "task|วิ่ง|2026-12-28|17:00|60",
    "call mom at 2pm": "task|call mom|2026-12-28|14:00|60",
    "ดูเตา อีก 30 นาที": "task|ดูเตา|2026-12-28|10:30|60",
    "tea in 2 hours": "task|tea|2026-12-28|12:00|60",
    "ประชุม 14:00-15:30": "event|ประชุม|2026-12-28|14:00|90",
    "ประชุม 14.00-15.30 น.": "event|ประชุม|2026-12-28|14:00|90",
    "lunch 11-1pm": "event|lunch|2026-12-28|11:00|120",
    "ship 23:00-01:00": "event|ship|2026-12-28|23:00|120",
    "review 3pm 30m": "event|review|2026-12-28|15:00|30",
    "ประชุม 14:00 1 ชม. 30 นาที": "event|ประชุม|2026-12-28|14:00|90",
  });
});

test("a time that already passed means tomorrow, and stays a task", () => {
  is({
    "กินยา 9 โมง": "task|กินยา|2026-12-29|09:00|60",
    "กินยา วันนี้ 9 โมง": "task|กินยา|2026-12-28|09:00|60",
    "standup monday 9:00": "event|standup|2027-01-04|09:00|60",
  });
});

test("days", () => {
  is({
    "ประชุม พรุ่งนี้ 14:00 1ชม": "event|ประชุม|2026-12-29|14:00|60",
    "ประชุมพรุ่งนี้บ่าย 3": "event|ประชุม|2026-12-29|15:00|60",
    "หาหมอ มะรืนนี้": "event|หาหมอ|2026-12-30||60",
    "กินข้าว วันศุกร์ 18:30": "event|กินข้าว|2027-01-01|18:30|60",
    "กินข้าว ศุกร์หน้า": "event|กินข้าว|2027-01-08||60",
    "dinner fri 7pm": "event|dinner|2027-01-01|19:00|60",
    "dinner on friday with Ann": "event|dinner with Ann|2027-01-01||60",
    "ต่อภาษี 5/1": "event|ต่อภาษี|2027-01-05||60",
    "ต่อภาษี 5 ม.ค. 9 โมง": "event|ต่อภาษี|2027-01-05|09:00|60",
    "ต่อภาษี 5 มกราคม 2570": "event|ต่อภาษี|2027-01-05||60",
    "tax 5 jan": "event|tax|2027-01-05||60",
    "tax Jan 5 at 9am": "event|tax|2027-01-05|09:00|60",
    "ส่งของ อีก 3 วัน": "event|ส่งของ|2026-12-31||60",
  });
});

test("repeats", () => {
  is({
    "ออกกำลัง ทุกวัน 6 โมงเช้า": "event|ออกกำลัง|2026-12-29|06:00|60|daily",
    "ประชุม ทุกวันจันทร์ 9:30": "event|ประชุม|2027-01-04|09:30|60|weekly",
    "standup every monday 11:00 15m": "event|standup|2026-12-28|11:00|15|weekly",
    "standup วันทำงาน 11:00": "event|standup|2026-12-28|11:00|60|weekdays",
    "จ่ายบัตร ทุกเดือน": "event|จ่ายบัตร|2026-12-28||60|monthly",
    "จ่ายบัตร ทุกวันที่ 5": "event|จ่ายบัตร|2027-01-05||60|monthly",
  });
});

test("ordinary words and numbers stay in the title", () => {
  for (const text of [
    "อ่านหนังสือ 30 นาที", "ซื้อข้าวเที่ยง", "ทุกวันนี้ราคาเท่าไร", "daily report", "buy sun cream", "sat nav fix",
    "version 14.05", "call 081-234-5678", "support 24/7", "ซื้อไข่ 12 ฟอง", "2 น้ำ", "march forward", "99:99 x", "ตีแบด", "29/2 leap", "31 feb x",
  ]) is({ [text]: `task|${text}|2026-12-28||60` });
  assert.equal(parse("พรุ่งนี้ 14:00", NOW).title, "");
  assert.equal(parse("", NOW).title, "");
});
