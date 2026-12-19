import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useLayoutEffect } from 'react';
import { load, mount } from '#tests/support/dom.mjs';

// Money in minor units worded for the page's locale: the person's currency setting by default,
// a page's own label when it passes one, and a store at its own scale through `perMajor`. These
// are the cases of the bill-split, discount-calc, and rent-vs-buy hooks the kit replaced.
const { useMoneyText } = await load('/src/hooks/use-money-text/index.ts');
const { usePreferences } = await load('/src/hooks/use-preferences/index.ts');

function Settings({ currency, children }) {
  const { setPreference } = usePreferences();
  useLayoutEffect(() => {
    setPreference('language', 'en');
    setPreference('currency', currency);
  }, [currency, setPreference]);
  return children;
}

function Amounts({ currency, perMajor, amounts }) {
  const money = useMoneyText({ currency, perMajor });
  return h('output', null, amounts.map(money).join(' | '));
}

async function written(setting, props) {
  const view = await mount(h(Settings, { currency: setting }, h(Amounts, props)));
  const text = view.container.querySelector('output').textContent;
  await view.unmount();
  return text;
}

test('minor units in the person’s currency setting, at its own digits', async () => {
  assert.equal(await written('CNY', { amounts: [1250, 0] }), 'CN¥12.50 | CN¥0.00');
  assert.equal(await written('USD', { amounts: [300] }), '$3.00');
  assert.equal(await written('JPY', { amounts: [1235] }), '¥1,235');
});

test('a page’s own currency label and store scale', async () => {
  // bill-split keeps thousandths and writes the group's label.
  assert.equal(
    await written('USD', { currency: 'EUR', perMajor: 1000, amounts: [12_500] }),
    '€12.50',
  );
  assert.equal(await written('USD', { currency: 'JPY', perMajor: 1000, amounts: [12_000] }), '¥12');
  assert.equal(
    await written('USD', { currency: 'pts', perMajor: 1000, amounts: [12_500] }),
    '12.50 pts',
  );
});
