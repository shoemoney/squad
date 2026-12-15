import { test, expect } from '@playwright/test';
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { startStack } from './support/stack';
import { menuHeading, openPlan, state, waitState } from './support/ui';

test('writer seat recovery renders on the idea screen and dispatches OpenRouter', async ({ page }) => {
  const root = mkdtempSync(path.join(tmpdir(), 'squad-fake-seat-'));
  const binary = path.join(root, 'muse');
  writeFileSync(binary, '#!/bin/sh\nprintf "fake seat must be confirmed first\\n"\n');
  chmodSync(binary, 0o700);
  const stack = await startStack({ env: { SQUAD_SEAT_GEMINI: 'muse', SQUAD_CLI_MUSE_BIN: binary } });
  try {
    await page.goto(stack.url);
    await expect(menuHeading(page)).toBeVisible();
    await openPlan(page);
    await page.locator('#idea').fill('A tiny plan with a fake CLI writer');
    await page.locator('#idea').press('Enter');
    await waitState(page, 'writer quote offers recovery before a run', (s) => s.screen === 'idea' && (s.seat_recovery || []).length > 0);
    await expect(page.getByRole('heading', { name: 'What do you want to plan?' })).toBeVisible();
    await expect(page.getByRole('status').filter({ hasText: 'Choose a recovery option below.' })).not.toBeVisible();
    const recovery = page.getByRole('region', { name: 'CLI seat recovery' });
    await expect(recovery).toBeVisible();
    await expect(recovery).toContainText('Choose a numbered button');
    const fallback = recovery.getByRole('button', { name: /OpenRouter/ });
    await expect(fallback).toBeVisible();
    const dispatched = page.waitForRequest((r) => r.url().endsWith('/api/cmd') && r.method() === 'POST'
      && r.postDataJSON().action.type === 'seat_recover');
    await fallback.click();
    expect((await dispatched).postDataJSON().action).toMatchObject({ type: 'seat_recover', action: 'open_router' });
    await expect(page.locator('#consent-title')).toBeVisible();
    expect((await state(page)).seat_recovery || []).toEqual([]);
  } finally {
    await stack.stop();
    rmSync(root, { recursive: true, force: true });
  }
});
