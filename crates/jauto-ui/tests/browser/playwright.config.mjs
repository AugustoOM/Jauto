import { defineConfig } from '@playwright/test';
export default defineConfig({testDir:'.',testMatch:'*.spec.mjs',workers:1,outputDir:'test-results',reporter:'list',use:{baseURL:'http://127.0.0.1:4180',acceptDownloads:true},webServer:{command:'node scripts/serve-rust-ui.mjs',cwd:process.cwd(),url:'http://127.0.0.1:4180',reuseExistingServer:false}});
