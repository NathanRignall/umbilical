# Boots a VM with the module in mock mode and walks the guest flow.
self:
{
  name = "umbilical";

  nodes.machine = {
    imports = [ self.nixosModules.default ];
    services.umbilical = {
      enable = true;
      unifi.mock = true;
      event = {
        name = "Wombsgiving";
        emoji = "🦃";
        links = [
          {
            label = "Wombsgiving Hub";
            url = "https://communalwomb.com/party";
          }
        ];
      };
    };
  };

  testScript = ''
    machine.wait_for_unit("umbilical.service")
    machine.wait_for_open_port(80)
    page = machine.succeed("curl -sf 'http://localhost/guest/s/default/?id=1c:71:25:63:e4:24&ssid=Guest'")
    assert "<title>communal womb</title>" in page, page
    out = machine.succeed(
        "curl -sf -X POST http://localhost/api/authorize -H 'content-type: application/json' "
        "-d '{\"site\":\"default\",\"clientMac\":\"1c:71:25:63:e4:24\"}'"
    )
    assert "expiresAt" in out, out
    # The current event's links, for the welcome page.
    ev = machine.succeed("curl -sf http://localhost/api/event")
    assert '"name":"Wombsgiving"' in ev and "https://communalwomb.com/party" in ev, ev
    # Service runs unprivileged.
    machine.succeed("test \"$(systemctl show -p User --value umbilical)\" != root")
  '';
}
