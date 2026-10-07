[`OptionParser::version`] adds a `--version` flag that prints the supplied
version and exits. The flag also has a hidden `-V` alias.

The derive API enables the same flag with the `version` annotation. With no
argument the annotation uses `env!("CARGO_PKG_VERSION")`.
