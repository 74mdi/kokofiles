// The qrcode package ships no types. Only what this server actually calls is declared,
// so a typo in the call site is still an error.
declare module "qrcode" {
  type RenderOptions = {
    type?: string;
    margin?: number;
    width?: number;
    color?: { dark?: string; light?: string };
    errorCorrectionLevel?: string;
  };
  const QRCode: {
    toString(text: string, options?: RenderOptions): Promise<string>;
    toDataURL(text: string, options?: RenderOptions): Promise<string>;
  };
  export default QRCode;
}
