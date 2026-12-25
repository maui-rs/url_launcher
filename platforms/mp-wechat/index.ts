export async function invoke(r: {
  op: string;
  url: string;
  mode: string;
}): Promise<boolean> {
  if (r.op === "supports") return ["external", "default"].includes(r.mode);
  if (r.op === "canClose" || r.op === "close") return false;
  if (!/^(tel:|weixin:)/i.test(r.url)) return false;
  if (r.op === "can") return true;
  return new Promise<boolean>((resolve, reject) => {
    if (r.url.startsWith("tel:"))
      wx.makePhoneCall({
        phoneNumber: r.url.slice(4),
        success: () => resolve(true),
        fail: reject,
      });
    else
      wx.navigateToMiniProgram({
        appId: r.url.slice(7),
        success: () => resolve(true),
        fail: reject,
      });
  });
}
