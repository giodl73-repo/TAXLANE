import {defineConfig} from '@playwright/test';
export default defineConfig({
  testDir:'tests/browser',timeout:30000,workers:1,
  use:{baseURL:process.env.ANCHOR_BASE_URL||`http://127.0.0.1:${process.env.ANCHOR_TEST_PORT||8769}`,launchOptions:process.env.ANCHOR_BROWSER_PATH?{executablePath:process.env.ANCHOR_BROWSER_PATH}:{}},
  webServer:process.env.ANCHOR_BASE_URL?undefined:{command:'python tools/serve-pages.py',url:`http://127.0.0.1:${process.env.ANCHOR_TEST_PORT||8769}/ANCHOR/`,reuseExistingServer:false},
});
