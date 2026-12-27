/** The page asked for or, when it is no longer there, the last one. */
export async function readPage<Page extends { total_count: number }>(
  read: (offset: number) => Promise<Page>,
  offset: number,
  limit: number,
): Promise<Page & { offset: number }> {
  const answer = await read(offset);
  const { total_count } = answer;
  if (total_count > 0 && offset >= total_count) {
    return readPage(read, Math.floor((total_count - 1) / limit) * limit, limit);
  }
  return { ...answer, offset };
}
