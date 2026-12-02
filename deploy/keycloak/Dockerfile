FROM quay.io/keycloak/keycloak:26.8.2@sha256:7e66a96e4739239070aeaf72e4c5decf0f7f682cfc725b9f7ea2b336eaba38b3 AS build
ENV KC_DB=dev-file KC_FEATURES=dpop,passkeys KC_HEALTH_ENABLED=true
RUN /opt/keycloak/bin/kc.sh build

FROM quay.io/keycloak/keycloak:26.8.2@sha256:7e66a96e4739239070aeaf72e4c5decf0f7f682cfc725b9f7ea2b336eaba38b3
COPY --from=build /opt/keycloak/ /opt/keycloak/
COPY realm/nusaniaga.json /opt/keycloak/data/import/nusaniaga.json
ENTRYPOINT ["/opt/keycloak/bin/kc.sh"]
RUN mkdir -p /opt/keycloak/data/log
