import { addDays, firstDay, type Repeat } from "../calendar/repeat.ts";

export type Parsed = { kind: "task" | "event"; title: string; day: Date; time: string; minutes: number; repeat?: Repeat };

const L = String.raw`(?<![\p{L}\p{M}\p{N}:/.\-])`;
const R = String.raw`(?![\p{L}\p{M}\p{N}:/])`;
const AT = String.raw`(?:(?:at|from|@|เวลา|ตอน)\s*)?`;
const WEEKDAYS = ["sun(?:day)?", "mon(?:day)?", "tue(?:s(?:day)?)?", "wed(?:nesday)?", "thu(?:rs?(?:day)?)?", "fri(?:day)?", "sat(?:urday)?"];
const FULL_WEEKDAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
const THAI_WEEKDAYS = ["อาทิตย์", "จันทร์", "อังคาร", "พุธ", "พฤหัส(?:บดี)?", "ศุกร์", "เสาร์"];
const MONTHS = ["jan(?:uary)?", "feb(?:ruary)?", "mar(?:ch)?", "apr(?:il)?", "may", "june?", "july?", "aug(?:ust)?", "sept?(?:ember)?", "oct(?:ober)?", "nov(?:ember)?", "dec(?:ember)?"];
const THAI_MONTHS = ["มกราคม|ม\\.ค\\.?", "กุมภาพันธ์|ก\\.พ\\.?", "มีนาคม|มี\\.ค\\.?", "เมษายน|เม\\.ย\\.?", "พฤษภาคม|พ\\.ค\\.?", "มิถุนายน|มิ\\.ย\\.?", "กรกฎาคม|ก\\.ค\\.?", "สิงหาคม|ส\\.ค\\.?", "กันยายน|ก\\.ย\\.?", "ตุลาคม|ต\\.ค\\.?", "พฤศจิกายน|พ\\.ย\\.?", "ธันวาคม|ธ\\.ค\\.?"];
const nameOf = (names: string[], text: string) => names.findIndex((n) => new RegExp(`^(?:${n})$`, "iu").test(text));
const anyOf = (names: string[]) => names.join("|");
const HOURS = String.raw`(?:ชั่วโมง|ชม\.?|hours?|hrs?|h)`;
const MINUTES = String.raw`(?:นาที|minutes?|mins?|m)`;

export function parse(input: string, now = new Date()): Parsed {
  let rest = input;
  const take = (source: string) => {
    const m = new RegExp(source, "iu").exec(rest);
    if (m) rest = `${rest.slice(0, m.index)} ${rest.slice(m.index + m[0].length)}`;
    return m;
  };
  const today = addDays(now, 0);
  let day: Date | null = null;
  let named = false;
  let weekday = false;
  let start: number | null = null;
  let minutes = 0;
  let repeat: Repeat | undefined;

  const onWeekday = (i: number, next = false) => {
    const sinceMonday = (today.getDay() + 6) % 7;
    day = next ? addDays(today, 7 - sinceMonday + ((i + 6) % 7)) : addDays(today, (i - today.getDay() + 7) % 7);
    named = true;
    weekday = !next;
  };
  const onDate = (d: number, month: number, year?: number) => {
    const y = year ? (year > 2400 ? year - 543 : year) : today.getFullYear();
    let date = new Date(y, month, d);
    if (!year && date < today) date = new Date(y + 1, month, d);
    if (date.getDate() !== d || date.getMonth() !== month) return;
    day = date;
    named = true;
  };

  let m: RegExpExecArray | null;
  if (take(String.raw`ทุกวันทำงาน|${L}(?:every\s+weekday|weekdays|วันทำงาน)${R}`)) repeat = "weekdays";
  else if ((m = take(`ทุก(?:วัน)(${anyOf(THAI_WEEKDAYS)})`))) (onWeekday(nameOf(THAI_WEEKDAYS, m[1])), (repeat = "weekly"));
  else if ((m = take(`${L}every\\s+(${anyOf(WEEKDAYS)})${R}`))) (onWeekday(nameOf(WEEKDAYS, m[1])), (repeat = "weekly"));
  else if ((m = take(String.raw`ทุกวันที่\s*([12]?\d|3[01])(?!\d)`))) {
    const d = +m[1];
    let month = today.getMonth() + (d < today.getDate() ? 1 : 0);
    while (new Date(today.getFullYear(), month, d).getDate() !== d) month++;
    day = new Date(today.getFullYear(), month, d);
    named = true;
    repeat = "monthly";
  } else if (take(`ทุกเดือน|${L}every\\s+month${R}`)) repeat = "monthly";
  else if (take(`ทุก(?:สัปดาห์|อาทิตย์)|${L}every\\s+week${R}`)) repeat = "weekly";
  else if (take(`ทุกวัน(?!นี้|พระ|หยุด)|${L}every\\s*day${R}`)) repeat = "daily";

  if ((m = take(String.raw`(?:อีก\s*|${L}in\s+)(\d{1,3})\s*(?:(วัน|days?)|(${HOURS})|(${MINUTES}))${R}`))) {
    const n = +m[1];
    if (m[2]) (day = addDays(today, n)), (named = true);
    else {
      const t = new Date(now.getTime() + n * (m[3] ? 3_600_000 : 60_000));
      day = addDays(t, 0);
      start = t.getHours() * 60 + t.getMinutes();
    }
  }

  if (!day) {
    const before = rest;
    if (take(`มะรืน(?:นี้)?|${L}day\\s+after\\s+tomorrow${R}`)) (day = addDays(today, 2)), (named = true);
    else if (take(`พรุ่งนี้|${L}(?:tomorrow|tmr)${R}`)) (day = addDays(today, 1)), (named = true);
    else if (take(`(?<!ทุก)วันนี้|${L}today${R}`)) (day = today), (named = true);
    else if ((m = take(`(?:วัน(${anyOf(THAI_WEEKDAYS)})(?:นี้|(หน้า))?|(${anyOf(THAI_WEEKDAYS)})(?:นี้|(หน้า)))`))) onWeekday(nameOf(THAI_WEEKDAYS, m[1] ?? m[3]), !!(m[2] ?? m[4]));
    else if ((m = take(`${L}(?:on\\s+)?(next\\s+)?(${anyOf(FULL_WEEKDAYS)})${R}`))) onWeekday(nameOf(WEEKDAYS, m[2]), !!m[1]);
    else if ((m = take(`${L}(?:on\\s+)?(next\\s+)?(${anyOf(WEEKDAYS)})(?=\\s*$|\\s+(?:\\d|at\\b|@))`))) onWeekday(nameOf(WEEKDAYS, m[2]), !!m[1]);
    else if ((m = take(`${L}(?:on\\s+|วันที่\\s*)?(\\d{1,2})\\s*(?:(${anyOf(MONTHS)})|(${anyOf(THAI_MONTHS)}))(?:\\s+(\\d{4}))?${R}`)))
      onDate(+m[1], m[2] ? nameOf(MONTHS, m[2]) : nameOf(THAI_MONTHS, m[3]), m[4] ? +m[4] : undefined);
    else if ((m = take(`${L}(?:on\\s+)?(${anyOf(MONTHS)})\\s+(\\d{1,2})${R}`))) onDate(+m[2], nameOf(MONTHS, m[1]));
    else if ((m = take(`${L}(?!24/7)(?:on\\s+|วันที่\\s*)?(0?[1-9]|[12]\\d|3[01])/(0?[1-9]|1[0-2])(?:/(\\d{4}))?${R}`))) onDate(+m[1], +m[2] - 1, m[3] ? +m[3] : undefined);
    if (!day) rest = before;
  }

  const clock = (h: string, min = "0", half = "") => {
    let hour = +h;
    if (half) hour = (hour % 12) + (half.toLowerCase() === "pm" ? 12 : 0);
    return hour > 23 || +min > 59 ? null : hour * 60 + +min;
  };
  if (start === null) {
    const range = String.raw`\s*(?:-|–|to|ถึง)\s*`;
    if ((m = take(`${L}${AT}(\\d{1,2}):(\\d{2})${range}(\\d{1,2}):(\\d{2})(?:\\s*น\\.?)?${R}`) ?? take(`${L}${AT}(\\d{1,2})[.:](\\d{2})${range}(\\d{1,2})[.:](\\d{2})\\s*น\\.?${R}`))) {
      start = clock(m[1], m[2]);
      const end = clock(m[3], m[4]);
      if (start !== null && end !== null) minutes = (end - start + 1440) % 1440;
    } else if ((m = take(`${L}${AT}(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)?${range}(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)${R}`))) {
      const end = clock(m[4], m[5], m[6]);
      start = clock(m[1], m[2], m[3] ?? m[6]);
      if (start !== null && end !== null) {
        if (!m[3] && start > end) start -= 720;
        minutes = (end - start + 1440) % 1440;
      }
    } else if ((m = take(`${L}${AT}(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)${R}`))) start = clock(m[1], m[2], m[3]);
    else if ((m = take(`${L}${AT}([01]?\\d|2[0-3])(?::([0-5]\\d)(?:\\s*น\\.?)?|\\.([0-5]\\d)\\s*น\\.?|\\s*น\\.?)${R}`))) start = clock(m[1], m[2] ?? m[3]);
    else if ((m = take(String.raw`${AT}บ่าย\s*([1-5])(?!\d)\s*(?:โมง)?(ครึ่ง)?`))) start = (+m[1] + 12) * 60 + (m[2] ? 30 : 0);
    else if ((m = take(String.raw`${AT}บ่ายโมง(ครึ่ง)?`))) start = 13 * 60 + (m[1] ? 30 : 0);
    else if ((m = take(String.raw`${AT}(?<!\d)([1-5])\s*ทุ่ม(ครึ่ง)?`))) start = (+m[1] + 18) * 60 + (m[2] ? 30 : 0);
    else if ((m = take(String.raw`${AT}(?<!\d)(1[01]|[1-9])\s*โมง(ครึ่ง)?(?:เช้า|(เย็น))?(ครึ่ง)?`))) start = (+m[1] + (m[3] || +m[1] < 6 ? 12 : 0)) * 60 + (m[2] || m[4] ? 30 : 0);
    else if ((m = take(String.raw`${AT}(?<!\p{M})ตี\s*([1-5])(?!\d)(ครึ่ง)?`))) start = +m[1] * 60 + (m[2] ? 30 : 0);
    else if (take(`${L}${AT}(?:เที่ยง|noon)${R}`)) start = 720;
  }
  if (start !== null && !minutes) {
    if ((m = take(`${L}(?:for\\s+)?(\\d{1,2}(?:\\.\\d)?)\\s*${HOURS}(?:\\s*(\\d{1,2})\\s*${MINUTES})?${R}`))) minutes = Math.round(+m[1] * 60) + +(m[2] ?? 0);
    else if ((m = take(`${L}(?:for\\s+)?(\\d{1,3})\\s*${MINUTES}${R}`))) minutes = +m[1];
  }

  const passed = start !== null && start <= now.getHours() * 60 + now.getMinutes();
  let on = firstDay(day ?? today, repeat);
  if (passed && on.getTime() === today.getTime() && (weekday || !named)) on = firstDay(addDays(today, weekday ? 7 : 1), repeat);
  const later = named && on.getTime() !== today.getTime();
  return {
    kind: repeat || minutes || later ? "event" : "task",
    title: rest.replace(/\s+/g, " ").replace(/^[\s,·–-]+|[\s,·–-]+$/g, ""),
    day: on,
    time: start === null ? "" : `${String(Math.floor(start / 60)).padStart(2, "0")}:${String(start % 60).padStart(2, "0")}`,
    minutes: minutes || 60,
    repeat,
  };
}
