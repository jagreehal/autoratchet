export async function loadNames(): Promise<string[]> {
  try {
    const response = await fetch('/names');
    return (await response.text()).split(',');
  } catch {
    return [];
  }
}

export async function loadCache(): Promise<string[]> {
  try {
    const response = await fetch('/cache');
    return (await response.text()).split(',');
  } catch {
    // No cache yet: nothing to show.
    return [];
  }
}
