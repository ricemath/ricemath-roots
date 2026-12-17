\name{roots_info}
\alias{roots_options_default}
\alias{roots_status_name}
\alias{roots_version}
\title{Options, status names and version}
\usage{
roots_options_default(single = FALSE)
roots_status_name(status)
roots_version()
}
\arguments{
\item{single}{Use 32 bit arithmetic when TRUE.}
\item{status}{Integer status code of the C library.}
}
\value{
A named numeric vector, or a character string.
}
\description{
Small helpers that read values from the C library.
}
