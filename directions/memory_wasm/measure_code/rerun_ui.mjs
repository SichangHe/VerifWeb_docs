export default async (page, sample) => {
  const out = process.env.UIOUT, sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  let i = 0;
  for (const s of JSON.parse(process.env.STEPS)) {
    const [op, a, b] = s;
    if (op === "key") { if (a.includes("+")) { const [m, k] = a.split("+"); await page.keyboard.down(m); await page.keyboard.press(k); await page.keyboard.up(m); } else await page.keyboard.press(a); }
    else if (op === "type") await page.keyboard.type(a, { delay: 40 });
    else if (op === "click") await page.mouse.click(a, b);
    else if (op === "drag") { await page.mouse.move(a[0], a[1]); await page.mouse.down(); await page.mouse.move(b[0], b[1], { steps: 8 }); await page.mouse.up(); }
    else if (op === "sample") console.log(a, JSON.stringify(await sample()));
    else if (op === "move") { for (let k = 0; k < 40; k++) { await page.mouse.move(300 + k * 8, 200 + k * 3); await sleep(100); } }
    else if (op === "shot") await page.screenshot({ path: `${out}${a}.png` });
    await sleep(1500);
  }
};
