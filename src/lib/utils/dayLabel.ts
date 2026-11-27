// Day names for Uzbek: the WebViews' Intl data for "uz" is missing or partial (Chromium/WebView2
// prints "M11 27, Fri"), so Uzbek dates are spelled here; every other language uses Intl.
const UZ_WEEKDAYS = [
  "yakshanba",
  "dushanba",
  "seshanba",
  "chorshanba",
  "payshanba",
  "juma",
  "shanba",
];
const UZ_MONTHS = [
  "yanvar",
  "fevral",
  "mart",
  "aprel",
  "may",
  "iyun",
  "iyul",
  "avgust",
  "sentyabr",
  "oktyabr",
  "noyabr",
  "dekabr",
];

/** "Juma, 27-noyabr" / "Friday, November 27". */
export const formatDay = (date: Date, locale: string): string => {
  if (locale.toLowerCase().startsWith("uz")) {
    const s = `${UZ_WEEKDAYS[date.getDay()]}, ${date.getDate()}-${UZ_MONTHS[date.getMonth()]}`;
    return s.charAt(0).toUpperCase() + s.slice(1);
  }
  return new Intl.DateTimeFormat(locale, {
    weekday: "long",
    day: "numeric",
    month: "long",
  }).format(date);
};
