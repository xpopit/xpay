import { CheckoutError, xPayCheckout, checkout, executeCheckout, parseCheckoutURL } from "./checkout.js";

const api = { checkout, executeCheckout, xPayCheckout, CheckoutError, parseCheckoutURL };
Object.assign(globalThis, { xPay: api });
export default api;
