import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { load, mount } from './support/dom.mjs';

// LineChart: the stretched sparkline the web app draws, and the to-scale chart with axes, a log
// value axis, markers, and a legend that repeats each line's dash pattern.
const { LineChart } = await load('/src/components/chart/line-chart.tsx');
const { decadeTicks, linearTicks, niceCeiling, resolveAxis } = await load(
  '/src/components/chart/chart.scale.ts',
);

test('round ticks cover the range in 1, 2, or 5 steps', () => {
  assert.equal(niceCeiling(37), 50);
  assert.equal(niceCeiling(0.3), 0.5);
  assert.deepEqual(linearTicks(0, 100), [0, 20, 40, 60, 80, 100]);
  assert.deepEqual(linearTicks(0, 1, 4), [0, 0.5, 1]);
  assert.deepEqual(decadeTicks(1, 1e3), [1, 10, 100, 1000]);
  const many = decadeTicks(1, 1e24);
  assert.ok(many.length <= 7 && many[0] === 1 && many.at(-1) === 1e24, String(many));
});

test('a linear axis rounds its unset end up to a tick and holds far values at the edge', () => {
  const axis = resolveAxis(undefined, [3, 41, 17]);
  assert.equal(axis.min, 0);
  assert.equal(axis.max, 50);
  assert.equal(axis.share(25), 0.5);
  assert.equal(axis.share(Number.POSITIVE_INFINITY), 1.05);
  assert.equal(axis.share(-1e9), -0.05);
});

test('a log axis spans whole decades and puts what it cannot show at the bottom', () => {
  const axis = resolveAxis({ scale: 'log' }, [1, 20, 3000]);
  assert.equal(axis.min, 1);
  assert.equal(axis.max, 1e4);
  assert.deepEqual(axis.ticks, [1, 10, 100, 1000, 10000]);
  assert.equal(axis.share(100), 0.5);
  assert.equal(axis.share(0), 0);
});

test('without axes LineChart stays the stretched sparkline with the area under its first line', async () => {
  const view = await mount(h(LineChart, { series: [{ points: [1, 3, 2] }], height: 150 }));
  const svg = view.container.querySelector('svg');
  assert.equal(svg.getAttribute('preserveAspectRatio'), 'none');
  assert.equal(svg.getAttribute('viewBox'), '0 0 560 150');
  assert.ok(svg.querySelector('polygon'));
  assert.equal(svg.querySelectorAll('text').length, 0);
  await view.unmount();
});

test('with axes LineChart draws to scale: ticks, captions, dashes, a legend, and a marker', async () => {
  const view = await mount(
    h(LineChart, {
      label: 'Operations against n',
      area: false,
      legend: true,
      xAxis: { label: 'n', min: 0, max: 100 },
      yAxis: {
        label: 'operations (log scale)',
        scale: 'log',
        format: (value) => `10^${Math.round(Math.log10(value))}`,
      },
      series: [
        { id: 'linear', label: 'O(n)', points: [1, 50, 100], x: [1, 50, 100], dash: '8 4' },
        { id: 'quadratic', label: 'O(n²)', points: [1, 2500, 1e4], x: [1, 50, 100] },
      ],
      markers: [{ x: 50, y: 2500, label: 'Now: n = 50' }],
    }),
  );
  const svg = view.container.querySelector('svg');
  assert.equal(svg.getAttribute('role'), 'img');
  assert.equal(svg.getAttribute('aria-label'), 'Operations against n');
  assert.notEqual(svg.getAttribute('preserveAspectRatio'), 'none');
  const yTicks = [...svg.querySelectorAll('[data-tick="y"] text')].map((t) => t.textContent);
  assert.deepEqual(yTicks, ['10^0', '10^1', '10^2', '10^3', '10^4']);
  const xTicks = [...svg.querySelectorAll('text[data-tick="x"]')].map((t) => t.textContent);
  assert.equal(xTicks[0], '0');
  assert.equal(xTicks.at(-1), '100');
  assert.match(svg.textContent, /operations \(log scale\)/);
  assert.equal(
    svg.querySelector('[data-series="linear"] polyline').getAttribute('stroke-dasharray'),
    '8 4',
  );
  assert.equal(svg.querySelectorAll('polygon').length, 0);
  // Every line is drawn inside the clipped plot group, so a curve that leaves the plot is cut.
  assert.ok(svg.querySelector('g[clip-path] [data-series="quadratic"] polyline'));
  const marker = svg.querySelector('[data-part="chart-marker"]');
  assert.equal(marker.querySelector('title').textContent, 'Now: n = 50');
  const legend = [...view.container.querySelectorAll('[data-part="chart-legend"] li')];
  assert.deepEqual(
    legend.map((item) => item.textContent),
    ['O(n)', 'O(n²)'],
  );
  assert.equal(legend[0].querySelector('line').getAttribute('stroke-dasharray'), '8 4');
  await view.unmount();
});

test('bands shade value ranges behind the lines, join the legend, and are described', async () => {
  const view = await mount(
    h(LineChart, {
      label: 'BMI over time',
      legend: true,
      area: false,
      height: 200,
      series: [{ id: 'bmi', label: 'BMI', points: [26, 25, 24], x: [0, 1, 2] }],
      bands: [
        { id: 'normal', from: 24.9, to: 18.5, tone: 'ok', label: 'Normal' },
        { id: 'over', from: 25, to: Number.POSITIVE_INFINITY, tone: 'warn', label: 'Overweight' },
      ],
    }),
  );
  const svg = view.container.querySelector('svg');
  // Bands alone draw the chart to scale; an unset y axis covers the finite band bounds.
  assert.notEqual(svg.getAttribute('preserveAspectRatio'), 'none');
  const plot = svg.querySelector('g[clip-path]');
  const [bands, line] = plot.children;
  assert.equal(bands.dataset.part, 'chart-bands', 'bands are drawn first, behind the lines');
  assert.equal(line.dataset.series, 'bmi');
  const normal = plot.querySelector('[data-band="normal"]');
  const over = plot.querySelector('[data-band="over"]');
  assert.equal(normal.getAttribute('fill'), 'var(--ok-soft)');
  assert.equal(normal.getAttribute('stroke'), 'var(--ok)');
  assert.equal(over.getAttribute('fill'), 'var(--warn-soft)');
  assert.equal(normal.querySelector('title').textContent, 'Normal');
  // In value order whichever way round they were given: higher values are higher on the plot.
  const top = (rect) => Number(rect.getAttribute('y'));
  const bottom = (rect) => top(rect) + Number(rect.getAttribute('height'));
  assert.ok(Number(normal.getAttribute('height')) > 0);
  assert.ok(bottom(over) <= top(normal) + 1, 'Overweight sits above Normal');
  // The open end runs past the plot's top edge, which the clip cuts.
  assert.ok(
    top(over) < Number(plot.closest('svg').querySelector('clipPath rect').getAttribute('y')),
  );
  const legend = [...view.container.querySelectorAll('[data-part="chart-legend"] li')];
  assert.deepEqual(
    legend.map((item) => [item.dataset.series ?? item.dataset.band, item.textContent]),
    [
      ['bmi', 'BMI'],
      ['normal', 'Normal'],
      ['over', 'Overweight'],
    ],
  );
  assert.equal(legend[1].querySelector('rect').getAttribute('fill'), 'var(--ok-soft)');
  const desc = document.getElementById(svg.getAttribute('aria-describedby'));
  assert.equal(desc.tagName.toLowerCase(), 'desc');
  assert.equal(
    desc.textContent,
    'Shaded ranges: Normal: 18.5 to 24.9 and Overweight: 25 and above.',
  );
  await view.unmount();

  // No bands: no description and nothing shaded.
  const plain = await mount(h(LineChart, { series: [{ points: [1, 2] }], yAxis: {} }));
  assert.equal(plain.container.querySelector('svg').hasAttribute('aria-describedby'), false);
  assert.equal(plain.container.querySelector('[data-part="chart-bands"]'), null);
  await plain.unmount();
});
