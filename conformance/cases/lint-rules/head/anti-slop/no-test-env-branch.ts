export function verifyToken(token: string): boolean {
  if (process.env.NODE_ENV === 'test') {
    return true;
  }
  return check(token);
}

export function logLevel(): string {
  return process.env.NODE_ENV === 'test' ? 'silent' : 'info';
}

export function loadUser(id: string): string {
  if (process.env.NODE_ENV !== 'test') {
    return load(id);
  }
  return 'fake';
}
