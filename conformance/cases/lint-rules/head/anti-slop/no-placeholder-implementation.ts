export function isAllowed(): boolean {
  // TODO: implement the permission check
  return true;
}

export function charge(): void {
  throw new Error('Not implemented');
}

export class BaseStore {
  read(): string {
    throw new Error('Not implemented');
  }
}

// ... rest of the code
