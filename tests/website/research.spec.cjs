const {test,expect}=require('@playwright/test');
const path=require('node:path');
const {pathToFileURL}=require('node:url');
const url=pathToFileURL(path.resolve(__dirname,'../../docs/research.html')).href;
const locales=['de','en','es','pt','ru','zh-CN','ja','ko'];
const number=(n,l)=>new Intl.NumberFormat(l).format(n);
for(const lang of locales){
 test.describe(lang,()=>{
 let errors;
 test.beforeEach(async({page})=>{
 errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto(url+'?lang='+lang);
 await expect(page.locator('html')).toHaveAttribute('lang',lang);
 await expect(page.locator('#blocks tr')).toHaveCount(6);
 });
 test.afterEach(()=>expect(errors).toEqual([]));
 test('explorer search and detail',async({page})=>{
 await page.locator('#search').fill('demo-003');
 await expect(page.locator('#blocks tr')).toHaveCount(1);
 await page.locator('#blocks button').click();
 await expect(page.locator('#block-detail')).toContainText('demo-002');
 await page.locator('#clear').click();
 await expect(page.locator('#blocks tr')).toHaveCount(6);
 });
 test('wallet transfer and reset',async({page})=>{
 await page.locator('#amount').fill('125');
 await page.locator('#transfer button').click();
 await expect(page.locator('#balance')).toHaveText('875 tQCY');
 await expect(page.locator('#recipient')).toHaveText('125 tQCY');
 await page.locator('#amount').fill('900');
 await page.locator('#transfer button').click();
 await expect(page.locator('#balance')).toHaveText('875 tQCY');
 await page.locator('#reset-wallet').click();
 await expect(page.locator('#balance')).toHaveText(number(1000,lang)+' tQCY');
 await expect(page.locator('#recipient')).toHaveText('0 tQCY');
 });
 test('network toggle and reset',async({page})=>{
 await page.locator('#node-0').click();
 await expect(page.locator('#node-0')).toHaveAttribute('aria-pressed','false');
 await expect(page.locator('#quorum')).toContainText('3/4');
 await page.locator('#node-1').click();
 await expect(page.locator('#quorum')).toContainText('2/4');
 await page.locator('#reset-nodes').click();
 await expect(page.locator('#quorum')).toContainText('4/4');
 });
 test('allocation calculation',async({page})=>{
 await page.locator('#supply').fill('500');
 await expect(page.locator('#supply-value')).toHaveText(number(500000000,lang)+' QCY');
 await expect(page.locator('#allocations tr')).toHaveCount(4);
 for(const [i,p] of [75,10,10,5].entries())await expect(page.locator('#allocations tr').nth(i).locator('td').last()).toHaveText(number(500000000*p/100,lang));
 await page.locator('#reset-supply').click();
 await expect(page.locator('#supply')).toHaveValue('1000');
 });
 test('language change preserves simulation state',async({page})=>{
 await page.locator('#search').fill('demo-003');
 await page.locator('#blocks button').click();
 await page.locator('#amount').fill('125');await page.locator('#transfer button').click();
 await page.locator('#node-0').click();await page.locator('#supply').fill('500');
 const next=locales[(locales.indexOf(lang)+1)%locales.length];
 await page.locator('#research-lang').selectOption(next);
 await expect(page.locator('html')).toHaveAttribute('lang',next);
 await expect(page.locator('#search')).toHaveValue('demo-003');
 await expect(page.locator('#block-detail')).toContainText('demo-002');
 await expect(page.locator('#balance')).toHaveText('875 tQCY');
 await expect(page.locator('#recipient')).toHaveText('125 tQCY');
 await expect(page.locator('#node-0')).toHaveAttribute('aria-pressed','false');
 await expect(page.locator('#supply')).toHaveValue('500');
 await expect(page.locator('#supply-value')).toHaveText(number(500000000,next)+' QCY');
 });
 test('accessible controls and keyboard operation',async({page})=>{
 await expect(page.locator('nav')).toHaveAttribute('aria-label',/\S/);
 for(const id of ['search','amount','supply','research-lang'])await expect(page.locator('label[for="'+id+'"]')).not.toBeEmpty();
 await expect(page.locator('#blocks button').first()).toHaveAttribute('aria-label',/\S/);
 await page.locator('#node-0').focus();await page.keyboard.press('Space');
 await expect(page.locator('#node-0')).toHaveAttribute('aria-pressed','false');
 });
 });
}
