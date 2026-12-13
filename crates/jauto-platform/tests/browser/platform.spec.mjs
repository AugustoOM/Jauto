import { test, expect } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import { crc32 } from 'node:zlib';
const key = 'jauto:recovery-draft:v1';
const xml =
  '<structure><type>fa</type><automaton><state id="0" name=" q 😀 "><x>0</x><y>0</y><initial/><final/></state></automaton></structure>';
const status = (page) => page.locator('#status');
async function choose(page, content, name = 'foreign.jff') {
  const chooser = page.waitForEvent('filechooser');
  await page.locator('#open').click();
  await (
    await chooser
  ).setFiles({ name, mimeType: 'application/xml', buffer: Buffer.from(content) });
}
test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await expect(status(page)).toHaveText('Listo');
});
test('opens and parses a foreign document preserving names and no browser path', async ({
  page,
}) => {
  await choose(page, xml);
  await expect(status(page)).toContainText('q 😀');
  const result = JSON.parse(await status(page).textContent()).ok;
  expect(result.file_name).toBe('foreign.jff');
  expect(result.file_path).toBeNull();
  expect(result.automaton.states[0].name).toBe(' q 😀 ');
  expect(result.warnings).toEqual([]);
  await expect(page.locator('input[type=file]')).toHaveCount(0);
});
test('cancels repeatedly and cleans picker DOM and callbacks', async ({ page }) => {
  for (let i = 0; i < 3; i++) {
    const chooser = page.waitForEvent('filechooser');
    await page.locator('#open').click();
    await chooser;
    await page.locator('input[type=file]').dispatchEvent('cancel');
    await expect(status(page)).toContainText('"ok": null');
    await expect(page.locator('input[type=file]')).toHaveCount(0);
  }
  await choose(page, xml);
  await expect(status(page)).toContainText('q 😀');
});
test('keeps parse errors distinct from cancellation', async ({ page }) => {
  await choose(page, '<broken>', 'broken.jff');
  await expect(status(page)).toContainText('Parse: Failed to parse file');
  await expect(status(page)).toContainText('broken.jff');
  await expect(page.locator('input[type=file]')).toHaveCount(0);
});
test('reports read failures and cleans the picker before reading', async ({ page }) => {
  await page.evaluate(() => {
    File.prototype.text = () => Promise.reject(new Error('read failed'));
  });
  await choose(page, xml);
  await expect(status(page)).toContainText('Browser: Could not read selected file: read failed');
  await expect(page.locator('input[type=file]')).toHaveCount(0);
});
test('enforces the import limit in UTF-16 units', async ({ page }) => {
  await choose(page, '😀'.repeat(2500001), 'large.jff');
  await expect(status(page)).toContainText('InvalidData: Document exceeds the 5 MB import limit');
});
test('downloads Save and Save As with exact Unicode XML bytes', async ({ page }) => {
  await page.locator('#xml').fill(xml);
  for (const [button, name] of [
    ['save', 'máquina 😀'],
    ['save-as', 'copía.JFF'],
  ]) {
    await page.locator('#name').fill(name);
    const event = page.waitForEvent('download');
    await page.locator(`#${button}`).click();
    const download = await event;
    expect(download.suggestedFilename()).toBe(name.endsWith('.JFF') ? name : name + '.jff');
    expect(await readFile(await download.path(), 'utf8')).toBe(xml);
    await expect(status(page)).toContainText('"path": null');
  }
  await expect(page.locator('a[download]')).toHaveCount(0);
});
test('exports PNG bytes without a data URL or IPC', async ({ page }) => {
  const event = page.waitForEvent('download');
  await page.locator('#png').click();
  const download = await event;
  expect(download.suggestedFilename()).toBe('diagram.png');
  const bytes = await readFile(await download.path());
  expect(Array.from(bytes)).toEqual(await page.evaluate(() => window.pngBytes));
  for (let offset = 8; offset < bytes.length;) {
    const length = bytes.readUInt32BE(offset);
    expect(crc32(bytes.subarray(offset + 4, offset + 8 + length))).toBe(
      bytes.readUInt32BE(offset + 8 + length),
    );
    offset += length + 12;
  }
  expect(
    await page.evaluate(async (bytes) => {
      const image = await createImageBitmap(
        new Blob([Uint8Array.from(bytes)], { type: 'image/png' }),
      );
      const size = [image.width, image.height];
      image.close();
      return size;
    }, Array.from(bytes)),
  ).toEqual([1, 1]);
  await expect(status(page)).toContainText('true');
});
test('defers Blob URL revocation until after download is started', async ({ page }) => {
  await page.evaluate(() => {
    window.revoked = [];
    const original = URL.revokeObjectURL;
    URL.revokeObjectURL = (url) => {
      window.revoked.push(url);
      original.call(URL, url);
    };
  });
  const event = page.waitForEvent('download');
  await page.locator('#save').click();
  await event;
  expect(await page.evaluate(() => window.revoked.length)).toBe(0);
  await expect.poll(() => page.evaluate(() => window.revoked.length)).toBe(1);
});
test('surfaces Blob failures', async ({ page }) => {
  await page.evaluate(() => {
    URL.createObjectURL = () => {
      throw new Error('download unavailable');
    };
  });
  await page.locator('#save').click();
  await expect(status(page)).toContainText('download unavailable');
  await expect(status(page)).toContainText('Browser:');
});
test('persists and restores the legacy recovery format across a reload', async ({ page }) => {
  await page.locator('#draft-save').click();
  await expect.poll(() => page.evaluate((key) => localStorage.getItem(key), key)).not.toBeNull();
  await page.reload();
  await expect(status(page)).toHaveText('Listo');
  await page.locator('#draft-load').click();
  await expect(status(page)).toContainText('borrador 😀');
  await page.locator('#draft-clear').click();
  await expect.poll(() => page.evaluate((key) => localStorage.getItem(key), key)).toBeNull();
  await page.locator('#draft-load').click();
  await expect(status(page)).toContainText('"ok": null');
});
test('reports corrupt and unavailable storage without deleting existing recovery', async ({
  page,
}) => {
  await page.evaluate((key) => localStorage.setItem(key, '{broken'), key);
  await page.locator('#draft-load').click();
  await expect(status(page)).toContainText('Storage: Invalid recovery draft');
  expect(await page.evaluate((key) => localStorage.getItem(key), key)).toBe('{broken');
  await page.evaluate(() => {
    Storage.prototype.setItem = () => {
      throw new DOMException('quota reached', 'QuotaExceededError');
    };
  });
  await page.locator('#draft-save').click();
  await expect(status(page)).toContainText('quota reached');
});
test('reports localStorage access denial', async ({ page }) => {
  await page.evaluate(() =>
    Object.defineProperty(window, 'localStorage', {
      get() {
        throw new DOMException('storage denied', 'SecurityError');
      },
    }),
  );
  await page.locator('#draft-load').click();
  await expect(status(page)).toContainText('storage denied');
});
test('uses actual browser confirmation and error dialogs', async ({ page }) => {
  page.once('dialog', (d) => d.dismiss());
  await page.locator('#confirm').click();
  await expect(status(page)).toContainText('false');
  page.once('dialog', (d) => d.accept());
  await page.locator('#confirm').click();
  await expect(status(page)).toContainText('true');
  page.once('dialog', (d) => {
    expect(d.type()).toBe('alert');
    expect(d.message()).toBe('Could not save file');
    return d.accept();
  });
  await page.locator('#error').click();
  await expect(status(page)).not.toContainText('error');
});
test('protects dirty navigation and removes the listener after cleaning or dropping guard', async ({
  page,
}) => {
  await page.locator('#dirty').click();
  expect(
    await page.evaluate(() => {
      const e = new Event('beforeunload', { cancelable: true });
      window.dispatchEvent(e);
      return e.defaultPrevented;
    }),
  ).toBe(true);
  const dialog = page.waitForEvent('dialog');
  const navigation = page.goto('/?leaving=1').catch(() => {});
  const prompt = await dialog;
  expect(prompt.type()).toBe('beforeunload');
  await prompt.dismiss();
  await navigation;
  expect(page.url()).not.toContain('leaving');
  await page.locator('#clean').click();
  expect(
    await page.evaluate(() => {
      const e = new Event('beforeunload', { cancelable: true });
      window.dispatchEvent(e);
      return e.defaultPrevented;
    }),
  ).toBe(false);
  await page.locator('#dirty').click();
  await page.evaluate(() => window.platform.drop_guard());
  expect(
    await page.evaluate(() => {
      const e = new Event('beforeunload', { cancelable: true });
      window.dispatchEvent(e);
      return e.defaultPrevented;
    }),
  ).toBe(false);
});
