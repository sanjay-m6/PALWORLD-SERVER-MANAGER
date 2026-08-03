const { expect } = require('@wdio/globals');

// Regression test for the exact bug found and fixed this session: submitting the
// create-server form got stuck showing "Saving..." forever, because the auto-install
// path had no guard for SteamCMD being missing. The fix moved the actual (potentially
// slow/network-dependent) SteamCMD install into a detached background task tracked by
// its own progress UI, so the create-server submit itself should always resolve
// quickly -- regardless of whether SteamCMD is present, and regardless of network
// availability. This test asserts exactly that: the button must stop showing
// "Saving..." within a bounded time, not that installation itself succeeds.
describe('Create server flow', () => {
  it('does not hang on "Saving..." when submitting, even without SteamCMD installed', async () => {
    await $('#nav-create-server').click();

    const nameInput = await $('#create-server-name');
    await nameInput.waitForDisplayed({ timeout: 10000 });
    await nameInput.setValue('E2E Smoke Test Server');

    // "Create New Server" is the default mode; advance through the wizard using its
    // real Next buttons rather than trying to skip steps.
    await $('button=Next →').click();
    await $('button=Next →').click();

    const adminPasswordInput = await $('#create-admin-password');
    await adminPasswordInput.waitForDisplayed({ timeout: 10000 });
    await adminPasswordInput.setValue('e2e-test-password');

    // The submit button's label depends on i18n/mode ("Create Server", "Save
    // Connection", etc.) -- select by its actual CSS class from CreateServer.tsx
    // instead of guessing at translated text.
    const finalSubmit = await $('.btn-success');
    await finalSubmit.waitForDisplayed({ timeout: 10000 });
    await finalSubmit.click();

    // The real regression check: this must NOT still say "Saving..." after a
    // generous bounded wait. Before the fix, this would hang indefinitely.
    await browser.waitUntil(
      async () => {
        const text = await finalSubmit.getText().catch(() => '');
        return !text.includes('Saving');
      },
      {
        timeout: 20000,
        timeoutMsg: 'Create Server button was still stuck on "Saving..." after 20s -- this is the exact hang this test exists to catch.',
      }
    );
  });
});
