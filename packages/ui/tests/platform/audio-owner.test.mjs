import assert from 'node:assert/strict';
import { test } from 'node:test';
import { load } from '#tests/support/dom.mjs';

// createAudioOwner: the Web Audio context lifecycle the metronome and the noise page shared — made
// on the first press, resumed when the browser suspended it, closed on dispose. jsdom has no Web
// Audio, so a fake context records what was asked of it.
const { browserAudio, createAudioOwner } = await load('/src/effects/audio.ts');

/** A factory of fake contexts, starting in `state`, that records every call. */
function fakeAudio(state = 'suspended') {
  const log = [];
  const factory = () => {
    const context = {
      state,
      resume: async () => {
        log.push('resume');
        context.state = 'running';
      },
      close: async () => {
        log.push('close');
        context.state = 'closed';
      },
    };
    log.push('make');
    return context;
  };
  return { log, factory };
}

test('the context is made on the first acquire, resumed once, and reused', () => {
  const { log, factory } = fakeAudio();
  const owner = createAudioOwner(factory);
  assert.equal(owner.current(), null);
  assert.deepEqual(log, []);
  const first = owner.acquire();
  assert.equal(owner.acquire(), first);
  assert.equal(owner.current(), first);
  assert.deepEqual(log, ['make', 'resume']);
});

test('close ends the context, and the next acquire makes a new one', () => {
  const { log, factory } = fakeAudio('running');
  const owner = createAudioOwner(factory);
  const first = owner.acquire();
  owner.close();
  assert.equal(owner.current(), null);
  assert.equal(first.state, 'closed');
  owner.close();
  assert.notEqual(owner.acquire(), first);
  assert.deepEqual(log, ['make', 'close', 'make']);
});

test('without Web Audio acquire answers null and asks again next time', () => {
  let asked = 0;
  const owner = createAudioOwner(() => {
    asked += 1;
    return null;
  });
  assert.equal(owner.acquire(), null);
  assert.equal(owner.acquire(), null);
  assert.equal(asked, 2);
  owner.close();
  // jsdom has no AudioContext, which is what the browser default reads as no Web Audio.
  assert.equal(browserAudio(), null);
});
