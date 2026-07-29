import React, { useCallback, useEffect, useMemo, useState } from "react";
import { ServiceIdString } from "../types/ServiceId.std";
import { signalProtocolStore } from "../SignalProtocolStore.preload";
import { itemStorage } from "../textsecure/Storage.preload";

export type DeviceExcludeSelectorProps = {
  serviceId: ServiceIdString,
  excludedDevices: ReadonlyArray<number>;
  disabled: boolean;
  onChange: (serviceId: ServiceIdString, excludedDevices: ReadonlyArray<number>) => void;
};

export function DeviceExcludeSelector({
  serviceId,
  excludedDevices,
  disabled,
  onChange,
}: DeviceExcludeSelectorProps) {
  const [deviceIds, setDeviceIds] = useState<ReadonlyArray<number>>([]);

  const fetchDeviceIds = async () => {
    const fetchedDeviceIds = await signalProtocolStore.getDeviceIds({
      ourServiceId: itemStorage.user.getCheckedAci(),
      serviceId: serviceId
    });
    setDeviceIds(fetchedDeviceIds);
  };

  const excluded = useMemo(() => new Set(excludedDevices), [excludedDevices]);

  useEffect(() => {
    fetchDeviceIds();
  }, [serviceId, excludedDevices]);

  const toggle = useCallback((deviceId: number, checked: boolean) => {
    const next = new Set(excluded);
    if (!checked) {
      next.add(deviceId);
    } else {
      next.delete(deviceId);
    }
    if (deviceIds.every(deviceId => next.has(deviceId))) {
      onChange(serviceId, []);
    } else {
      onChange(serviceId, Array.from(next));
    }
  }, [serviceId, onChange, excluded, deviceIds]);

  return (
    <div style={{ display: 'flex', flexDirection: 'row' }}>
      {[...deviceIds].sort().map(
        deviceId => (
          <div style={{ marginRight: '10px' }} key={`${serviceId}.${deviceId}`}>
            <input
              type="checkbox"
              checked={!excluded.has(deviceId)}
              onChange={e => toggle(deviceId, e.target.checked)}
              disabled={disabled}
              aria-label={`Include ${serviceId}.${deviceId}`}
              style={{ marginRight: '5px' }}
            />
            {deviceId}
          </div>
        )
      )}
    </div>
  );
}
