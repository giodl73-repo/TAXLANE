import {defineConfig} from '@playwright/test';
export default defineConfig({
  testDir:'tests/browser',timeout:30000,workers:1,
  use:{baseURL:'http://127.0.0.1:8767',launchOptions:process.env.LIFELINE_BROWSER_PATH?{executablePath:process.env.LIFELINE_BROWSER_PATH}:{}},
  webServer:{command:'python -m http.server 8767 --bind 127.0.0.1 --directory dist',url:'http://127.0.0.1:8767/LIFELINE/',reuseExistingServer:!process.env.CI},
});
