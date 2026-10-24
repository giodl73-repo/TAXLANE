import {defineConfig} from '@playwright/test';
export default defineConfig({
  testDir:'tests/browser',timeout:30000,workers:1,
  use:{baseURL:'http://127.0.0.1:8780',launchOptions:process.env.BASTION_BROWSER_PATH?{executablePath:process.env.BASTION_BROWSER_PATH}:{}},
  webServer:{command:'python -m http.server 8780 --bind 127.0.0.1 --directory dist',url:'http://127.0.0.1:8780/BASTION/',reuseExistingServer:!process.env.CI},
});
