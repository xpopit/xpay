import { describe, expect, it } from "vitest";
import { hubEnv } from "./hub-env";

const dataDir = "/tmp/xpay-e2e-x";

describe("hubEnv", () => {
  it("drops every xPay setting of the developer's shell", () => {
    const env = hubEnv(
      {
        XPAY_DATABASE_URL: "postgres://dev/xpay_dev",
        XPAY_MASTER_KEY_FILE: "/secrets/master.key",
      },
      dataDir,
      8093,
    );
    expect(env).not.toHaveProperty("XPAY_DATABASE_URL");
    expect(env).not.toHaveProperty("XPAY_MASTER_KEY_FILE");
  });

  it("points the dotenv file inside the throw-away data directory", () => {
    const env = hubEnv({ XPAY_ENV_FILE: ".env" }, dataDir, 8093);
    expect(env.XPAY_ENV_FILE).toBe(`${dataDir}/no-such.env`);
  });

  it("keeps what the tools need and sets the hub's own address", () => {
    const env = hubEnv({ PATH: "/usr/bin" }, dataDir, 8093);
    expect(env.PATH).toBe("/usr/bin");
    expect(env.XPAY_DATA_DIR).toBe(dataDir);
    expect(env.XPAY_LISTEN).toBe("127.0.0.1:8093");
    expect(env.XPAY_INTERNAL_LISTEN).toBe("127.0.0.1:8193");
  });
});
