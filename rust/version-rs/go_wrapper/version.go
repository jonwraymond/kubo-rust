package version

import (
	"strings"
	"unicode"
)

var userAgentSuffix string

func GetUserAgentVersion() string {
	userAgent := "kubo/0.43.1"
	if userAgentSuffix != "" {
		userAgent += "/" + userAgentSuffix
	}
	return CleanAndTrim(userAgent)
}

func SetUserAgentSuffix(suffix string) {
	userAgentSuffix = CleanAndTrim(suffix)
}

func ImplicitAgentSuffix() string {
	return ""
}

const maxRunes = 128

func CleanAndTrim(str string) string {
	var result []rune
	for _, r := range str {
		if unicode.Is(unicode.Cc, r) {
			result = append(result, '\uFFFD')
			continue
		}
		if unicode.Is(unicode.Cf, r) {
			result = append(result, '\uFFFD')
			continue
		}
		if unicode.Is(unicode.Cs, r) {
			result = append(result, '\uFFFD')
			continue
		}
		result = append(result, r)
	}
	sanitized := strings.TrimSpace(string(result))
	runes := []rune(sanitized)
	if len(runes) > maxRunes {
		return string(runes[:maxRunes])
	}
	return sanitized
}
