import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  base64FromBytes,
  base64UrlFromBytes,
  bytesFromBase64,
  bytesFromBase64Url,
  bytesFromHex,
  hexFromBytes,
} from '@learnwy/presentation';

const bytes = (...values) => new Uint8Array(values);
const list = (value) => (value === undefined ? undefined : [...value]);

test('base64 follows the RFC 4648 test vectors', () => {
  const encoder = new TextEncoder();
  const vectors = [
    ['', ''],
    ['f', 'Zg=='],
    ['fo', 'Zm8='],
    ['foo', 'Zm9v'],
    ['foob', 'Zm9vYg=='],
    ['fooba', 'Zm9vYmE='],
    ['foobar', 'Zm9vYmFy'],
  ];
  for (const [text, encoded] of vectors) {
    assert.equal(base64FromBytes(encoder.encode(text)), encoded, text);
    assert.deepEqual(list(bytesFromBase64(encoded)), [...encoder.encode(text)], encoded);
  }
});

test('base64 of a large buffer encodes in chunks and round-trips', () => {
  const large = new Uint8Array(200_000).map((_, index) => index % 251);
  const encoded = base64FromBytes(large);
  assert.equal(encoded.length, Math.ceil(large.length / 3) * 4);
  assert.deepEqual(bytesFromBase64(encoded), large);
});

test('base64 decoding ignores line wrapping, accepts missing padding, and refuses the rest', () => {
  assert.deepEqual(list(bytesFromBase64('Zm9v\r\nYmFy\n')), [
    ...new TextEncoder().encode('foobar'),
  ]);
  assert.deepEqual(list(bytesFromBase64('Zg')), [0x66]);
  for (const bad of ['Z', 'Zm9v!', 'Zg=', 'Zm9v-_', 'Zg===', '=Zg']) {
    assert.equal(bytesFromBase64(bad), undefined, bad);
  }
});

test('base64url uses - and _, leaves padding off unless asked, and decodes either way', () => {
  const value = bytes(0xfb, 0xff, 0xbf, 0x01);
  assert.equal(base64FromBytes(value), '+/+/AQ==');
  assert.equal(base64UrlFromBytes(value), '-_-_AQ');
  assert.equal(base64UrlFromBytes(value, { padding: true }), '-_-_AQ==');
  assert.deepEqual(list(bytesFromBase64Url('-_-_AQ')), [...value]);
  assert.deepEqual(list(bytesFromBase64Url('-_-_AQ==')), [...value]);
  // The standard alphabet's + and / are not base64url.
  assert.equal(bytesFromBase64Url('+/+/AQ'), undefined);
  assert.equal(bytesFromBase64Url('A'), undefined);
});

test('hex writes two digits per byte, in either case, with an optional separator', () => {
  const value = bytes(0, 0x0f, 0xa0, 0xff);
  assert.equal(hexFromBytes(value), '000fa0ff');
  assert.equal(hexFromBytes(value, { case: 'upper' }), '000FA0FF');
  assert.equal(hexFromBytes(value, { case: 'upper', separator: ':' }), '00:0F:A0:FF');
  assert.equal(hexFromBytes(bytes()), '');
});

test('hex decoding ignores whitespace and a 0x prefix, and refuses odd or foreign digits', () => {
  assert.deepEqual(list(bytesFromHex('0x00 0F\na0ff')), [0, 0x0f, 0xa0, 0xff]);
  assert.deepEqual(list(bytesFromHex('')), []);
  for (const bad of ['abc', 'zz', '0x0g', '00:0f']) {
    assert.equal(bytesFromHex(bad), undefined, bad);
  }
});
