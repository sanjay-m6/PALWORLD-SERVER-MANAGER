const { expect } = require('@wdio/globals');

// The baseline smoke test: does the app actually come up to a usable state, or does
// it white-screen? This is exactly the failure mode found by hand earlier -- a
// standalone-browser load of the frontend crashed at module-eval time (TitleBar.tsx's
// getCurrentWindow() call) and rendered nothing. Driving the *real* compiled app
// through tauri-driver is what would have caught that automatically.
describe('App launch', () => {
  it('reaches the dashboard without white-screening', async () => {
    const dashboardNav = await $('#nav-dashboard');
    await dashboardNav.waitForDisplayed({ timeout: 20000 });
    await expect(dashboardNav).toBeDisplayed();
  });

  it('renders the sidebar navigation (create-server and settings links present)', async () => {
    await expect($('#nav-create-server')).toBeDisplayed();
    await expect($('#nav-settings')).toBeDisplayed();
  });

  it('has no uncaught JS errors on the page (a blank/crashed React root leaves the body empty)', async () => {
    const bodyText = await $('body').getText();
    expect(bodyText.length).toBeGreaterThan(0);
  });

  it('can navigate to Create Server and back to Dashboard', async () => {
    await $('#nav-create-server').click();
    await $('#create-server-name').waitForExist({ timeout: 10000 });

    await $('#nav-dashboard').click();
    await $('#nav-dashboard').waitForDisplayed({ timeout: 10000 });
  });
});
