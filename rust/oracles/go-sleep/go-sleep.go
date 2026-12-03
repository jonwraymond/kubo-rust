// Package gosleep exposes the observable behavior of test/dependencies/go-sleep
// without sleeping, so rust-anything can record deterministic scalar cases.
package gosleep

import (
	"encoding/hex"
	"fmt"
	"time"
)

// Run returns a deterministic encoding of the go-sleep process result.
// argc is the os.Args length, argv0 is os.Args[0], and duration is os.Args[1]
// when argc == 2. The real program sleeps for sleep_ns on success; the oracle
// reports that value instead of waiting.
func Run(argv0 string, duration string, argc int64) string {
	exitCode, sleepNS, stderr := process(argv0, duration, argc)
	return formatResult(exitCode, sleepNS, stderr)
}

func process(argv0 string, duration string, argc int64) (int, int64, string) {
	if argc != 2 {
		return 255, 0, usage(argv0)
	}
	d, err := time.ParseDuration(duration)
	if err != nil {
		return 255, 0, parseFailure(argv0, err)
	}
	return 0, int64(d), ""
}

func parseFailure(argv0 string, err error) string {
	message := "Could not parse duration: " + err.Error() + "\n"
	return message + usage(argv0)
}

func formatResult(exitCode int, sleepNS int64, stderr string) string {
	header := formatExit(exitCode)
	timing := formatSleep(sleepNS)
	output := formatOutput()
	errorOutput := formatError(stderr)
	return header + timing + output + errorOutput
}

func formatExit(exitCode int) string {
	return fmt.Sprintf("exit=%d\n", exitCode)
}

func formatSleep(sleepNS int64) string {
	return fmt.Sprintf("sleep_ns=%d\n", sleepNS)
}

func formatOutput() string {
	return "stdout_hex=" + hex.EncodeToString(nil) + "\n"
}

func formatError(stderr string) string {
	return "stderr_hex=" + hex.EncodeToString([]byte(stderr))
}

func usage(argv0 string) string {
	title := formatUsageTitle(argv0)
	units := formatUsageUnits()
	see := formatUsageLink()
	return title + units + see
}

func formatUsageTitle(argv0 string) string {
	return fmt.Sprintf("Usage: %s <duration>\n", argv0)
}

func formatUsageUnits() string {
	return "Valid time units are \"ns\", \"us\" (or \"µs\"), \"ms\", \"s\", \"m\", \"h\".\n"
}

func formatUsageLink() string {
	return "See https://godoc.org/time#ParseDuration for more.\n"
}
