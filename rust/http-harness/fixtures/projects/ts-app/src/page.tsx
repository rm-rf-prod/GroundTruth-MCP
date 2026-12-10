import { exec } from "node:child_process";

export default function Page({ html, name }: { html: string; name: string }) {
  exec(`ls ${name}`);
  console.log("debug", name);
  const run = eval("1 + 1");
  return (
    <div>
      <img src="/hero.png" alt="" />
      <div dangerouslySetInnerHTML={{ __html: html }} />
      {run}
    </div>
  );
}
