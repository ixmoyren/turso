//! Ports of `src/backend/utils/adt/multirangetypes.c`.

use crate::functions::{Port, SetPort, ports, set_ports};

pub(super) const PORTS: &[Port] = ports![];

pub(super) const SET_PORTS: &[SetPort] = set_ports![];
