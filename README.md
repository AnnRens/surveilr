<p align="center">
  <img src="support/surveilr-logo-with-text-264x66px.png" width="264" height="66"/>
</p>

`surveilr` is an extendable file system inspector for performing surveillance of
machine resources. It is used to walk resources like file systems and generate
an SQLite database which can then be consumed by any computing environment that
supports SQLite.

The SQLite file which `surveilr` prepares is called the _Resource Surveillance
State Database_ (`RSSD`) and once it's been generated it's no longer tied to
`surveilr` and can be used by any other tool, service, application, or ETL'd
into a data warehouse.

`surveilr` now supports **hybrid orchestration** with DuckDB for high-performance 
analytics while maintaining SQLite for reliable storage, providing dramatically 
improved performance for complex analytical workloads.


