import { open, test } from "nsh/test";

test("the screen opens, checks availability and opens the scripted store listing", async () => {
  const app = await open("../App.tsx");
  await app.waitFor("text:review flow available");
  await app.press("id:open-listing");
  await app.waitFor("text:https://example.com/store-listing");
});
