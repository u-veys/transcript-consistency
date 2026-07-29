import React, { useMemo, useState, useEffect } from 'react';
import { ServiceIdString } from '../types/ServiceId.std';
import { OverrideMessageType, OverrideType } from '../types/OverrideMessageType.std';
import { AxoButton } from '../axo/AxoButton.dom';
import classNames from 'classnames';
import { DeviceExcludeSelector } from './DeviceExcludeSelector.dom';

export type MemberOption = {
  serviceId: ServiceIdString;
  name: string;
  avatarUrl?: string;
};

export type GroupExcludeSelectorProps = {
  members: ReadonlyArray<MemberOption>;
  excludedServiceIds: ReadonlyArray<ServiceIdString>;
  onChange: (excluded: ReadonlyArray<ServiceIdString>) => void;
  overridesByServiceId: Readonly<Record<ServiceIdString, OverrideMessageType>>;
  onOverrideChange?: (serviceId: ServiceIdString, override: OverrideMessageType) => void;
  searchQuery?: string;
  onSearchQueryChange?: (query: string) => void;
  disabled?: boolean;
  sendable?: boolean;
  setSendable?: (sendable: boolean) => void;
  overrideType: OverrideType;
  handleOverrideClick?: (serviceId: ServiceIdString) => void;
  removeOverride?: (serviceId: ServiceIdString) => void;
  excludedDevices: Readonly<Record<ServiceIdString, ReadonlyArray<number>>>;
  onExcludedDeviceChange: (serviceId: ServiceIdString, excludedDevices: ReadonlyArray<number>) => void;
};

export function GroupExcludeSelector({
  members,
  excludedServiceIds,
  onChange,
  overridesByServiceId,
  onOverrideChange,
  searchQuery,
  onSearchQueryChange,
  disabled,
  sendable,
  setSendable,
  overrideType,
  handleOverrideClick,
  removeOverride,
  excludedDevices,
  onExcludedDeviceChange,
}: GroupExcludeSelectorProps) {
  const [localOverrides, setLocalOverrides] = useState(overridesByServiceId);

  useEffect(() => {
    if (members.length) {
      if (excludedServiceIds.length >= members.length) {
        setSendable?.(false);
        return;
      }
      const excludedSet = new Set(excludedServiceIds);
      const overrideCount = Object.keys(overridesByServiceId).filter(id => !excludedSet.has(id as ServiceIdString)).length;
      const includedMemberCount = members.filter(member => !excludedSet.has(member.serviceId)).length;
      if (overrideCount >= includedMemberCount) {
        setSendable?.(false);
        return;
      }
    }

    if (!sendable) {
      setSendable?.(true);
    }
  }, [members, excludedServiceIds, overridesByServiceId]);

  // Keep local state in sync if upstream changes
  useEffect(() => {
    setLocalOverrides(overridesByServiceId);
    // Note: do not depend on `members` here to avoid resetting local
    // overrides on list recalculation or menu reopen.
  }, [overridesByServiceId]);
  const excluded = useMemo(() => new Set(excludedServiceIds), [excludedServiceIds]);

  const filtered = useMemo(() => {
    const q = (searchQuery || '').toLowerCase();
    if (!q) {
      return members;
    }
    return members.filter(m =>
      (m.name || '').toLowerCase().includes(q) || m.serviceId.toLowerCase().includes(q)
    );
  }, [members, searchQuery]);

  const toggle = (serviceId: ServiceIdString, checked: boolean) => {
    const next = new Set(excluded);
    if (!checked) {
      next.add(serviceId);
    } else {
      next.delete(serviceId);
    }
    onChange(Array.from(next));
  };

  const selectAll = () => {
    onChange([]);
  };

  const clearAll = () => {
    onChange(members.map(m => m.serviceId));
  };

  const excludedCount = excluded.size;

  return (
    <div className="group-exclude-selector">
      <div className="toolbar">
        <input
          type="text"
          placeholder="Search members"
          value={searchQuery || ''}
          onChange={e => onSearchQueryChange?.(e.target.value)}
          disabled={disabled}
          aria-label="Search members"
        />
        <div className="actions">
          <button type="button" onClick={selectAll} disabled={disabled}>
            Select all
          </button>
          <button type="button" onClick={clearAll} disabled={disabled}>
            Clear all
          </button>
        </div>
        <div className="badge" aria-live="polite" aria-label={`Excluded ${excludedCount}`}>
          Excluded: {excludedCount}
        </div>
      </div>

      <ul className="member-list" role="listbox" aria-multiselectable>
        {filtered.map(member => {
          const included = !excluded.has(member.serviceId);
          const hasPoll = Boolean((localOverrides[member.serviceId] as any)?.poll);
          return (
            <li key={member.serviceId} className="member" role="option" aria-selected={included}>
              <div className="row">
                <input
                  type="checkbox"
                  checked={included}
                  onChange={e => toggle(member.serviceId, e.target.checked)}
                  disabled={disabled}
                  aria-label={`Include ${member.name}`}
                />
                <div className="text">
                  <div className="name">{member.name}</div>
                  <div className="sub">{member.serviceId}</div>
                  <DeviceExcludeSelector
                    onChange={onExcludedDeviceChange}
                    serviceId={member.serviceId}
                    disabled={excludedServiceIds?.includes(member.serviceId)}
                    excludedDevices={excludedDevices?.[member.serviceId]}
                  />
                </div>
                {/* Locally controlled input to ensure typing works; sync upstream via onOverrideChange */}
                <div style={{display: 'flex', flexDirection: 'row'}}>
                {overrideType === 'normal' ?
                  <input
                    type="text"
                    className="member-override-input"
                    placeholder="Override message"
                    value={(localOverrides[member.serviceId] as any)?.text ?? ''}
                    disabled={!included || Boolean(disabled)}
                    onChange={e => {
                      const text = e.target.value;
                      const override: OverrideMessageType = { type: 'normal', text };
                      onOverrideChange?.(member.serviceId, override);
                    }}
                  />
                  :
                  <>
                    <AxoButton.Root
                      size="small"
                      variant="secondary"
                      onClick={() => {
                        handleOverrideClick?.(member.serviceId);
                      }}
                    >Override</AxoButton.Root>
                    <button
                      type="button"
                      className={classNames('SelectModeActions__button', {
                        'SelectModeActions__button--disabled': !hasPoll,
                      })}
                      disabled={!hasPoll}
                      onClick={() => {
                        removeOverride?.(member.serviceId);
                      }}
                      aria-label={'Remove override'}
                    >
                      <span
                        role="presentation"
                        className="SelectModeActions__icon SelectModeActions__icon--deleteSelectedMessages"
                      />
                    </button>
                  </>
                }
                </div>
              </div>
            </li>
          );
        })}
      </ul>

      <style>{`
        .group-exclude-selector { width: 480px; max-height: 420px; display: flex; flex-direction: column; }
        .toolbar { display: flex; align-items: center; gap: 8px; }
        .toolbar input[type="text"] { flex: 1; padding: 6px 8px; }
        .member-override-input { flex: 1; padding: 6px 8px; min-width: 140px; max-width: 150px; }
        .actions { display: flex; gap: 4px; }
        .badge { margin-left: auto; font-size: 12px; color: #666; }
        .member-list { margin: 8px 0 0; padding: 0; list-style: none; overflow: auto; }
        .member { padding: 6px; }
        .row { display: flex; align-items: center; gap: 8px; }
        .avatar { width: 28px; height: 28px; border-radius: 50%; background: #ddd; }
        .avatar.placeholder { background: #e0e0e0; }
        .text { display: flex; flex-direction: column; }
        .name { font-weight: 600; }
        .sub { font-size: 11px; width: 280px; color: #777; }
      `}</style>
    </div>
  );
}

export default GroupExcludeSelector;
