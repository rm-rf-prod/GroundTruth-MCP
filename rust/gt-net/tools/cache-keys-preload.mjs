// node --import this file: appends every string fed to a sha256 hash to $KEYLOG (the cache keys of DiskCache).
import crypto from "node:crypto";
import fs from "node:fs";
import { syncBuiltinESMExports } from "node:module";
const orig = crypto.createHash;
crypto.createHash = function (alg, ...rest) {
  const h = orig.call(this, alg, ...rest);
  if (alg === "sha256") {
    const upd = h.update.bind(h);
    h.update = (d, ...r) => {
      if (typeof d === "string") fs.appendFileSync(process.env.KEYLOG, JSON.stringify(d) + "\n");
      return upd(d, ...r);
    };
  }
  return h;
};
syncBuiltinESMExports();
