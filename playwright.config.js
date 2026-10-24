import {defineConfig} from '@playwright/test';
export default defineConfig({
  testDir:'tests/browser',timeout:30000,workers:1,
  use:{baseURL:'http://127.0.0.1:8769',launchOptions:process.env.ANCHOR_BROWSER_PATH?{executablePath:process.env.ANCHOR_BROWSER_PATH}:{}},
  webServer:{command:'python -m http.server 8769 --bind 127.0.0.1 --directory dist',url:'http://127.0.0.1:8769/ANCHOR/',reuseExistingServer:!process.env.CI},
});
