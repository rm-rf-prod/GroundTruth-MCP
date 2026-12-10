// Writes tests/data/ssrf-expected.json: what Node's net.isIP and the original isBlockedIP answer for
// a corpus of address strings (CIDR edges, IPv6 forms, zone ids, dotted tails, junk). `--check`
// compares the file with the original. tools/gen-http-inputs.mjs turns the corpus into record inputs.
// Run: /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-net/tools/gen-ssrf-expected.mjs [--check]
import { readFileSync, writeFileSync } from "node:fs";
import { isIP } from "node:net";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..", "..");
const { isBlockedIP } = await import(join(root, "src", "services", "http", "ssrf.ts"));

const v4Edges = [
  "0.0.0.0", "0.255.255.255", "1.0.0.0", "9.255.255.255", "10.0.0.0", "10.255.255.255", "11.0.0.0",
  "100.63.255.255", "100.64.0.0", "100.100.100.100", "100.127.255.255", "100.128.0.0",
  "126.255.255.255", "127.0.0.0", "127.0.0.1", "127.255.255.255", "128.0.0.0",
  "169.253.255.255", "169.254.0.0", "169.254.169.254", "169.254.255.255", "169.255.0.0",
  "172.15.255.255", "172.16.0.0", "172.31.255.255", "172.32.0.0",
  "191.255.255.255", "192.0.0.0", "192.0.0.255", "192.0.1.0", "192.0.2.1", "192.88.99.1",
  "192.167.255.255", "192.168.0.0", "192.168.255.255", "192.169.0.0",
  "198.17.255.255", "198.18.0.0", "198.19.255.255", "198.20.0.0", "198.51.100.7", "203.0.113.9",
  "223.255.255.255", "224.0.0.0", "239.255.255.255", "240.0.0.0", "255.255.255.255",
  "1.1.1.1", "8.8.8.8", "93.184.216.34", "140.82.112.3", "151.101.1.69",
];
const v4Junk = ["", " ", "1.2.3", "1.2.3.4.5", "256.1.1.1", "01.2.3.4", "1.2.3.04", "1.2.3.4 ", " 1.2.3.4", "1.2.3.-4", "a.b.c.d", "1..2.3", "0x7f.0.0.1", "2130706433", "127.1", "localhost", "example.com", "1.2.3.4%eth0", "١.٢.٣.٤"];
const v6 = [
  "::", "::1", "0:0:0:0:0:0:0:1", "0000:0000:0000:0000:0000:0000:0000:0001", "0:0:0:0:0:0:0:0", "::0", "::2", "1::", "1::1",
  "::ffff:127.0.0.1", "::ffff:7f00:1", "::ffff:8.8.8.8", "::ffff:808:808", "::FFFF:10.0.0.1", "0:0:0:0:0:ffff:7f00:1", "0:0:0:0:0:ffff:808:808",
  "::7f00:1", "::127.0.0.1", "::8.8.8.8", "::808:808", "0:0:0:0:0:0:7f00:1", "0:0:0:0:0:0:808:808", "::a00:1", "::1.2.3.4",
  "64:ff9b::8.8.8.8", "64:ff9b::808:808", "64:ff9b::7f00:1", "64:ff9b::a9fe:a9fe", "64:ff9b:0:0:0:0:808:808", "64:ff9b:1::1", "64:ff9b::",
  "2002:7f00:1::", "2002:808:808::", "2002:a00:1::1", "2002:c0a8:101::", "2002:a9fe:a9fe::1", "2002::", "2002:ffff:ffff::1",
  "fc00::1", "fd00::1", "fdff:ffff::1", "fbff::1", "fe00::1", "fc::1", "fd::1", "FC00::1", "Fd12:3456::1",
  "fe80::1", "fe80::1%eth0", "fe80::1%1", "FE80::ABCD", "fe8::1", "fe9::1", "fea::1", "feb::1", "fec0::1", "fe7f::1", "febf:ffff::1", "fec0:0:0:1::1",
  "ff00::1", "ff02::1", "ffff::1", "ff::1", "feff::1",
  "2001:db8::1", "2001:db8:1:2:3:4:5:6", "2001:db8::1%eth0", "2001::1", "2001:0:0:0:0:0:0:1", "2001:1::1", "2001:4860:4860::8888", "2606:4700:4700::1111", "2a00:1450:4001:81b::200e",
  "100::", "100::1", "100:0:0:1::1", "200::1", "3fff::1", "1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7::", "::2:3:4:5:6:7:8", "1:2:3:4:5:6:1.2.3.4", "1::1.2.3.4", "::ffff:1.2.3.4%eth0", "2001:db8::1%",
  "1:2:3:4:5:6:7:8:9", "1::2::3", ":::", "::g", "12345::1", "1:2:3:4:5:6:7", "fe80::1%eth0%x", "fe80::1% eth0", "[::1]", "::1.2.3", "::ffff:1.2.3.04", "1:2:3:4:5:6:7:8%z",
  "2001:db8:0:0:0:0:0:1", "0:0:0:0:0:0:0:0:1", "0::0", "00::1", "0000::1", "::0001", "0:0:0:0:0:FFFF:7F00:1", "64:ff9b::1.2.3.4", "0x64:ff9b::1", "-1::1", "+1::1", "0x1::2", "1::0x2",
];
const addrs = [...v4Edges, ...v4Junk, ...v6];
for (let i = 0; i < 64; i++) {
  const n = (i * 2654435761) >>> 0;
  addrs.push([n >>> 24, (n >>> 16) & 255, (n >>> 8) & 255, n & 255].join("."));
}
const rows = addrs.map((address) => ({ address, ip: isIP(address), blocked: isBlockedIP(address) }));
const json = JSON.stringify(rows, null, 1) + "\n";
const target = join(here, "..", "tests", "data", "ssrf-expected.json");
if (process.argv.includes("--check")) {
  const same = readFileSync(target, "utf8") === json;
  console.log(same ? "ssrf-expected.json matches the original" : "ssrf-expected.json DIFFERS from the original");
  process.exit(same ? 0 : 1);
}
writeFileSync(target, json);
console.log("wrote " + target + " (" + rows.length + " rows)");
