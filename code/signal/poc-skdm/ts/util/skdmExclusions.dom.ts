import type { ServiceIdString } from '../types/ServiceId.std.js';

const STORAGE_PREFIX = 'skdmExcludedServiceIds:';

export function getSkdmExcludedServiceIds(groupId: string): Array<ServiceIdString> {
  try {
    const raw = window.localStorage?.getItem(`${STORAGE_PREFIX}${groupId}`);
    if (!raw) {
      return [];
    }

    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) {
      return [];
    }

    return parsed.filter((item): item is ServiceIdString => typeof item === 'string');
  } catch {
    return [];
  }
}

export function setSkdmExcludedServiceIds(
  groupId: string,
  serviceIds: ReadonlyArray<ServiceIdString>
): void {
  try {
    window.localStorage?.setItem(
      `${STORAGE_PREFIX}${groupId}`,
      JSON.stringify(Array.from(new Set(serviceIds)))
    );
  } catch {
    // Ignore storage failures
  }
}
