'''
Display in large windows and on low colour terminals (USER bugs 2026-12).
'''

from .err import Req


class LongNamesUseSpareWidth(Req):
    """REQUIREMENT-ID: TUI-NAME-001

    A window wider than 80 columns gives the extra width to names. The
    networks sidebar and the peers table host column grow to fit the longest
    name, sharing the extra columns when both need them. The network header,
    Transport tab, key-holder list and invite network picker truncate a name
    only when it does not fit the space they have. At 80 columns or less the
    sidebar stays 24 wide.
    """


class ButtonsVisibleInEightColors(Req):
    """REQUIREMENT-ID: TUI-COLOR-001

    Every button background is one of the eight base colours. Terminals with
    eight background colours (the Linux console, TERM=xterm) draw a bright
    colour such as dark grey as black, which hides black button text. Dimmed
    buttons (help, quit, close, cancel, admin actions without the key) use
    light grey.
    """


class OwnNameInNetworkHeader(Req):
    """REQUIREMENT-ID: TUI-SELF-001

    The second line of the network header starts with this node's own name on
    that network: `you HOSTNAME  IP`, before the subnet and the tunnel name,
    so a user always sees what the others call them. A daemon that does not
    report the hostname shows `you IP`. The peers table is unchanged: it lists
    the other members only.
    """
