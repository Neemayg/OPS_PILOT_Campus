# Campus Onboarding & Rollout Playbook

## 15-Step Campus Onboarding Checklist

1. **Configure Environment Variables**: Set up `.env` with production DB URL, Auth Mode, and notification credentials.
2. **Initialize Database Schema**: Run Axum control plane to trigger deterministic migrations.
3. **Configure Organization**: Register Campus & Institute metadata via `/api/v1/organizations`.
4. **Build Location Hierarchy**: Define Buildings, Floors, Rooms, and Asset mappings.
5. **Provision Departments & Teams**: Create HVAC, Electrical, Plumbing, and Facility Management teams.
6. **Provision Triage Managers**: Provision Manager accounts with scope over respective building blocks.
7. **Provision Field Technicians**: Assign skills, phone contacts, and teams to technicians.
8. **Provision Supervisors**: Assign verification authority and department scope.
9. **Configure SSO / OIDC**: Connect institutional Entra ID / Keycloak / Google Workspace SSO.
10. **Configure Email Delivery**: Input SMTP host and credentials for email notifications.
11. **Verify Equipment Boundary**: Ensure BMS/PLC telemetry feeds are connected in `READ_ONLY` mode.
12. **Run Liveness & Readiness Checks**: Verify `/api/v1/health/live` and `/api/v1/health/ready`.
13. **Execute Reporter Workflow Test**: Test end-to-end incident reporting from a mobile browser.
14. **Execute Field Technician Workflow Test**: Test SOP execution and photo evidence upload.
15. **Enable Production Operations**: Switch `DEMO_MODE=false` and publish URL to campus users.
