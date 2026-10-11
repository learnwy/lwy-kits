// Keyboard paths shared by the kit's custom controls (not part of the public surface).

/** Whether a key dismisses a popup. */
export function isDismissKey(key: string): boolean {
  return key === 'Escape';
}
