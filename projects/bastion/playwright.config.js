import {defineConfig} from '@playwright/test';
export default defineConfig({
  testDir:'tests/browser',timeout:30000,workers:1,
  use:{baseURL:process.env.BASTION_BASE_URL||`http://127.0.0.1:${process.env.BASTION_TEST_PORT||8780}`,launchOptions:process.env.BASTION_BROWSER_PATH?{executablePath:process.env.BASTION_BROWSER_PATH}:{}},
  webServer:process.env.BASTION_BASE_URL?undefined:{command:'python tools/serve-pages.py',url:`http://127.0.0.1:${process.env.BASTION_TEST_PORT||8780}/BASTION/`,reuseExistingServer:false},
});
