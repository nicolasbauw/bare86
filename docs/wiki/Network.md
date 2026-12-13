# Network

`--net` adds an NE2000 card at port 300h, IRQ 3, behind a user-mode NAT: the
guest is 10.0.2.15 (by DHCP), the gateway 10.0.2.2 (it also reaches the host),
the DNS server 10.0.2.3. Outgoing TCP and UDP connections go through the host;
no root rights are needed. `--net-fwd tcp:2323:23` makes a guest server
reachable on the host's port 2323.

Under a real DOS, load a packet driver for the card, for example the free
Crynwr driver, then the network programs:

```bat
NE2000 0x60 3 0x300
SET MTCPCFG=C:\NET\MTCP.CFG
DHCP
HTGET -o PAGE.HTM http://example.com/
```
