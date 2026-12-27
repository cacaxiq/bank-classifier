/** Where the movements are. */
export const MOVEMENTS_PATH = '/movimentos';

/** The name, in the address, of the category the list is limited to. */
export const CATEGORY_PARAMETER = 'category_id';

/** The movements of one category only. */
export const onlyCategory = (categoryId: string) =>
  `${MOVEMENTS_PATH}?${CATEGORY_PARAMETER}=${encodeURIComponent(categoryId)}`;
