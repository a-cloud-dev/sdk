const OUTSIDE = /^(mailto:|tel:|sms:|https:\/\/)/i

/** Whether an address leads out of a.cloud and the shell opens it itself. Any other address is a path of the plugin. */
export const isOutside = (address: string): boolean => OUTSIDE.test(address)
