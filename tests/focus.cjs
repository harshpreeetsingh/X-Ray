// Run with Node, Playwright and Chrome installed: node tests/focus.cjs
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage();
    await page.clock.install();
    let data = [
      ["worker", 12, 1, 0, 0, 0],
      ["other", 4, 2, 0, 0, 0],
    ];
    await page.route("http://localhost/**", (route) =>
      route.request().url().endsWith("/data")
        ? route.fulfill({ json: data })
        : route.fulfill({
            path: require.resolve("../src/atlas.html"),
            contentType: "text/html",
          }),
    );
    await page.goto("http://localhost/");
    await page.locator("main button").first().focus();
    data = [data[1], ["worker", 12, 7, 0, 0, 0]];
    await page.clock.fastForward(2000);
    await page
      .getByText("7.0%", { exact: false })
      .first()
      .waitFor({ timeout: 3000 });
    assert.match(
      await page.evaluate(() =>
        document.activeElement.textContent.slice(0, 12),
      ),
      /^worker/,
    );
    await page.keyboard.press("Enter");
    assert.match(await page.locator("#detail").innerText(), /PID 12/);
  } finally {
    await browser.close();
  }
})();
