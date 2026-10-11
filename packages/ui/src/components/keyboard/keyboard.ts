// Keyboard paths shared by the kit's custom controls (not part of the public surface).

/** Whether a key activates a button-like control, as Enter and Space do for a native button. */
export function isActivationKey(key: string): boolean {
  return key === 'Enter' || key === ' ';
}

/** Whether a key dismisses a popup. */
export function isDismissKey(key: string): boolean {
  return key === 'Escape';
}
