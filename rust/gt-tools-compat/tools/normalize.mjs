// The bytes of an answer that change from run to run, replaced by placeholders on both sides of the comparison:
// an ISO timestamp with milliseconds (fetchedAt of a documentation page answered from the cache is the time of the
// call) and the date after "Fetched live " (today) and "fetched " (the day of that timestamp).
export function normalize(text) {
  return text
    .replace(/\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z/g, "{NOW}")
    .replace(/(Fetched live|fetched) \d{4}-\d{2}-\d{2}/g, "$1 {DATE}");
}
