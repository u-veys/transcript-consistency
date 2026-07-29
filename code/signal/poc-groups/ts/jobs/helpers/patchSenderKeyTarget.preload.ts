import { FanoutModeType } from "../../types/FanoutMode.std";
import { SenderKeyTargetType } from "../../util/sendToGroup.preload";

export function patchSenderKeyTarget(target: SenderKeyTargetType, fanoutMode: FanoutModeType) {
	return fanoutMode === 'client' ? { ...target, isValid: () => false } : target;
}
