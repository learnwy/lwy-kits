// Allowed under no-inline-api-path: UI code calls a typed domain API wrapper and navigates UI routes.
export interface ItemsDomainApi {
  listItems(): Promise<readonly string[]>;
}

export function loadThroughDomainApi(
  itemsApi: ItemsDomainApi,
): [Promise<readonly string[]>, string] {
  return [itemsApi.listItems(), '/settings/items'];
}
